use crate::domain::entities::user::User;

pub trait OrderRepository: Send + Sync {
    fn save(&self, order: &Order) -> anyhow::Result<()>;
    fn find_by_id(&self, id: &str) -> anyhow::Result<Option<Order>>;
}
