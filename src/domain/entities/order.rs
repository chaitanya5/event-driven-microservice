use chrono::{DateTime, Utc};
/// Complete Domain Entity and Validation following Hexagonal Architecture principles
use std::fmt::{Display, Formatter};
use thiserror::Error;
use uuid::Uuid;

/// A uniquely identifiable order within the domain.
/// This is a rich domain entity that encapsulates business rules and invariants.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    status: OrderStatus,
    total_amount: Money,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Order {
    /// Creates a new Order from validated domain objects.
    /// The ID should be provided by the domain service or repository.
    pub fn new(id: OrderId, user_id: UserId, items: Vec<OrderItem>) -> Result<Self, OrderError> {
        if items.is_empty() {
            return Err(OrderError::EmptyOrder);
        }

        let total_amount = Self::calculate_total(&items);
        let now = Utc::now();

        Ok(Self {
            id,
            user_id,
            items,
            status: OrderStatus::Pending,
            total_amount,
            created_at: now,
            updated_at: now,
        })
    }

    /// Creates an Order from a creation request with a generated ID.
    /// This is typically used by domain services.
    pub fn from_request(request: CreateOrderRequest) -> Result<Self, OrderError> {
        Self::new(OrderId::generate(), request.user_id, request.items)
    }

    /// Updates the order status.
    /// Returns an error if the status transition is invalid.
    pub fn update_status(&mut self, new_status: OrderStatus) -> Result<(), OrderError> {
        if !self.status.can_transition_to(&new_status) {
            return Err(OrderError::InvalidStatusTransition {
                from: self.status.clone(),
                to: new_status,
            });
        }
        self.status = new_status;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Adds an item to the order if it's still pending.
    pub fn add_item(&mut self, item: OrderItem) -> Result<(), OrderError> {
        if self.status != OrderStatus::Pending {
            return Err(OrderError::CannotModifyNonPendingOrder);
        }
        self.items.push(item);
        self.total_amount = Self::calculate_total(&self.items);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Removes an item from the order if it's still pending.
    pub fn remove_item(&mut self, item_id: &str) -> Result<(), OrderError> {
        if self.status != OrderStatus::Pending {
            return Err(OrderError::CannotModifyNonPendingOrder);
        }

        let initial_len = self.items.len();
        self.items.retain(|item| item.id() != item_id);

        if self.items.len() == initial_len {
            return Err(OrderError::ItemNotFound {
                item_id: item_id.to_string(),
            });
        }

        if self.items.is_empty() {
            return Err(OrderError::EmptyOrder);
        }

        self.total_amount = Self::calculate_total(&self.items);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Calculates the total amount for the order items.
    fn calculate_total(items: &[OrderItem]) -> Money {
        let total_cents: u64 = items
            .iter()
            .map(|item| item.total_price().amount_in_cents())
            .sum();
        Money::from_cents(total_cents)
    }

    // Getters
    pub fn id(&self) -> &OrderId {
        &self.id
    }

    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }

    pub fn items(&self) -> &[OrderItem] {
        &self.items
    }

    pub fn status(&self) -> &OrderStatus {
        &self.status
    }

    pub fn total_amount(&self) -> &Money {
        &self.total_amount
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }
}

/// Domain-specific Order ID value object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OrderId(Uuid);

impl OrderId {
    /// Generates a new unique order ID.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates an OrderId from a string representation.
    pub fn from_string(id: &str) -> Result<Self, OrderIdError> {
        Uuid::parse_str(id)
            .map(Self)
            .map_err(|_| OrderIdError::INVALID_FORMAT)
    }

    /// Returns the string representation of the ID.
    pub fn to_string(&self) -> String {
        self.0.to_string()
    }

    /// Returns the inner UUID.
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for OrderId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
#[error("invalid order ID format")]
pub struct OrderIdError {
    #[source]
    source: Option<uuid::Error>,
}

impl OrderIdError {
    const INVALID_FORMAT: Self = Self { source: None };
}

/// Order status enumeration with business rules for transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
}

impl OrderStatus {
    /// Checks if the current status can transition to the new status.
    pub fn can_transition_to(&self, new_status: &OrderStatus) -> bool {
        match (self, new_status) {
            (OrderStatus::Pending, OrderStatus::Confirmed) => true,
            (OrderStatus::Pending, OrderStatus::Cancelled) => true,
            (OrderStatus::Confirmed, OrderStatus::Shipped) => true,
            (OrderStatus::Confirmed, OrderStatus::Cancelled) => true,
            (OrderStatus::Shipped, OrderStatus::Delivered) => true,
            _ => false,
        }
    }
}

impl Display for OrderStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "Pending"),
            OrderStatus::Confirmed => write!(f, "Confirmed"),
            OrderStatus::Shipped => write!(f, "Shipped"),
            OrderStatus::Delivered => write!(f, "Delivered"),
            OrderStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// An individual item within an order.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderItem {
    id: String,
    product_name: ProductName,
    quantity: Quantity,
    unit_price: Money,
}

impl OrderItem {
    /// Creates a new order item.
    pub fn new(
        id: String,
        product_name: ProductName,
        quantity: Quantity,
        unit_price: Money,
    ) -> Self {
        Self {
            id,
            product_name,
            quantity,
            unit_price,
        }
    }

    /// Calculates the total price for this item (quantity * unit_price).
    pub fn total_price(&self) -> Money {
        Money::from_cents(self.unit_price.amount_in_cents() * self.quantity.value() as u64)
    }

    // Getters
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn product_name(&self) -> &ProductName {
        &self.product_name
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn unit_price(&self) -> &Money {
        &self.unit_price
    }
}

/// A validated product name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProductName(String);

impl ProductName {
    /// Creates a new ProductName after validation.
    /// Trims whitespace and ensures the name is not empty.
    pub fn new(raw: &str) -> Result<Self, ProductNameError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(ProductNameError::Empty)
        } else if trimmed.len() > 200 {
            Err(ProductNameError::TooLong)
        } else if trimmed.len() < 2 {
            Err(ProductNameError::TooShort)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }

    /// Returns the product name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the length of the product name.
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl Display for ProductName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
pub enum ProductNameError {
    #[error("product name cannot be empty")]
    Empty,
    #[error("product name cannot be longer than 200 characters")]
    TooLong,
    #[error("product name must be at least 2 characters long")]
    TooShort,
}

/// A validated quantity value object.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Quantity(u32);

impl Quantity {
    /// Creates a new Quantity after validation.
    pub fn new(value: u32) -> Result<Self, QuantityError> {
        if value == 0 {
            Err(QuantityError::Zero)
        } else if value > 1000 {
            Err(QuantityError::TooLarge)
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the quantity value.
    pub fn value(&self) -> u32 {
        self.0
    }
}

impl Display for Quantity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
pub enum QuantityError {
    #[error("quantity cannot be zero")]
    Zero,
    #[error("quantity cannot be larger than 1000")]
    TooLarge,
}

/// Money value object representing monetary amounts in cents.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    amount_in_cents: u64,
}

impl Money {
    /// Creates a new Money instance from cents.
    pub fn from_cents(cents: u64) -> Self {
        Self {
            amount_in_cents: cents,
        }
    }

    /// Creates a new Money instance from dollars.
    pub fn from_dollars(dollars: f64) -> Result<Self, MoneyError> {
        if dollars < 0.0 {
            return Err(MoneyError::NegativeAmount);
        }
        let cents = (dollars * 100.0).round() as u64;
        Ok(Self::from_cents(cents))
    }

    /// Returns the amount in cents.
    pub fn amount_in_cents(&self) -> u64 {
        self.amount_in_cents
    }

    /// Returns the amount in dollars.
    pub fn amount_in_dollars(&self) -> f64 {
        self.amount_in_cents as f64 / 100.0
    }
}

impl Display for Money {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "${:.2}", self.amount_in_dollars())
    }
}

#[derive(Clone, Debug, Error)]
pub enum MoneyError {
    #[error("money amount cannot be negative")]
    NegativeAmount,
}

/// The fields required by the domain to create an Order.
/// This represents the data transfer object for order creation.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateOrderRequest {
    pub user_id: UserId,
    pub items: Vec<OrderItem>,
}

impl CreateOrderRequest {
    /// Creates a new order creation request.
    pub fn new(user_id: UserId, items: Vec<OrderItem>) -> Result<Self, CreateOrderRequestError> {
        if items.is_empty() {
            return Err(CreateOrderRequestError::EmptyOrder);
        }
        Ok(Self { user_id, items })
    }

    /// Returns the user ID.
    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }

    /// Returns the order items.
    pub fn items(&self) -> &[OrderItem] {
        &self.items
    }
}

#[derive(Debug, Clone, Error)]
pub enum CreateOrderRequestError {
    #[error("order cannot be empty")]
    EmptyOrder,
}

/// Errors that can occur during order creation.
#[derive(Debug, Clone, Error)]
pub enum CreateOrderError {
    #[error("order creation request is invalid: {0}")]
    InvalidRequest(#[from] CreateOrderRequestError),
    #[error("order operation failed: {0}")]
    OrderError(#[from] OrderError),
}

/// Domain errors related to Order operations.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum OrderError {
    #[error("order with ID '{id}' not found")]
    NotFound { id: String },
    #[error("order cannot be empty")]
    EmptyOrder,
    #[error("cannot modify order that is not pending")]
    CannotModifyNonPendingOrder,
    #[error("invalid status transition from {from} to {to}")]
    InvalidStatusTransition { from: OrderStatus, to: OrderStatus },
    #[error("item with ID '{item_id}' not found")]
    ItemNotFound { item_id: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_user_id() -> UserId {
        UserId::generate()
    }

    fn create_test_order_item() -> OrderItem {
        OrderItem::new(
            "item1".to_string(),
            ProductName::new("Test Product").unwrap(),
            Quantity::new(2).unwrap(),
            Money::from_cents(1000),
        )
    }

    #[test]
    fn test_order_creation() {
        let user_id = create_test_user_id();
        let items = vec![create_test_order_item()];
        let order_id = OrderId::generate();

        let order = Order::new(order_id.clone(), user_id.clone(), items).unwrap();

        assert_eq!(order.id(), &order_id);
        assert_eq!(order.user_id(), &user_id);
        assert_eq!(order.status(), &OrderStatus::Pending);
        assert_eq!(order.total_amount().amount_in_cents(), 2000); // 2 * 1000
    }

    #[test]
    fn test_empty_order_creation_fails() {
        let user_id = create_test_user_id();
        let order_id = OrderId::generate();

        let result = Order::new(order_id, user_id, vec![]);
        assert!(matches!(result, Err(OrderError::EmptyOrder)));
    }

    #[test]
    fn test_order_status_transitions() {
        let user_id = create_test_user_id();
        let items = vec![create_test_order_item()];
        let order_id = OrderId::generate();
        let mut order = Order::new(order_id, user_id, items).unwrap();

        // Valid transition: Pending -> Confirmed
        assert!(order.update_status(OrderStatus::Confirmed).is_ok());
        assert_eq!(order.status(), &OrderStatus::Confirmed);

        // Valid transition: Confirmed -> Shipped
        assert!(order.update_status(OrderStatus::Shipped).is_ok());
        assert_eq!(order.status(), &OrderStatus::Shipped);

        // Invalid transition: Shipped -> Pending
        assert!(order.update_status(OrderStatus::Pending).is_err());
    }

    #[test]
    fn test_product_name_validation() {
        assert!(ProductName::new("Valid Product").is_ok());
        assert!(ProductName::new("").is_err());
        assert!(ProductName::new("A").is_err()); // Too short
        assert!(ProductName::new(&"A".repeat(201)).is_err()); // Too long
    }

    #[test]
    fn test_quantity_validation() {
        assert!(Quantity::new(1).is_ok());
        assert!(Quantity::new(0).is_err()); // Zero
        assert!(Quantity::new(1001).is_err()); // Too large
    }

    #[test]
    fn test_money_creation() {
        let money = Money::from_cents(1250);
        assert_eq!(money.amount_in_cents(), 1250);
        assert_eq!(money.amount_in_dollars(), 12.50);

        let money_from_dollars = Money::from_dollars(12.50).unwrap();
        assert_eq!(money_from_dollars.amount_in_cents(), 1250);
    }

    #[test]
    fn test_order_item_total_price() {
        let item = OrderItem::new(
            "item1".to_string(),
            ProductName::new("Test Product").unwrap(),
            Quantity::new(3).unwrap(),
            Money::from_cents(500),
        );

        assert_eq!(item.total_price().amount_in_cents(), 1500); // 3 * 500
    }

    #[test]
    fn test_order_add_and_remove_items() {
        let user_id = create_test_user_id();
        let items = vec![create_test_order_item()];
        let order_id = OrderId::generate();
        let mut order = Order::new(order_id, user_id, items).unwrap();

        // Add item
        let new_item = OrderItem::new(
            "item2".to_string(),
            ProductName::new("Second Product").unwrap(),
            Quantity::new(1).unwrap(),
            Money::from_cents(750),
        );
        assert!(order.add_item(new_item).is_ok());
        assert_eq!(order.items().len(), 2);
        assert_eq!(order.total_amount().amount_in_cents(), 2750); // 2000 + 750

        // Remove item
        assert!(order.remove_item("item2").is_ok());
        assert_eq!(order.items().len(), 1);
        assert_eq!(order.total_amount().amount_in_cents(), 2000);

        // Try to remove non-existent item
        assert!(order.remove_item("nonexistent").is_err());
    }
}
