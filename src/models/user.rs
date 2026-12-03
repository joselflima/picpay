use sqlx::{FromRow, Type};

#[derive(Debug, PartialEq, Eq, Type)]
#[repr(i8)]
pub enum UserType {
    Common = 0,
    Merchant = 1,
}

#[derive(FromRow)]
pub struct User {
    pub id: i64,
    pub full_name: String,
    pub document: String,
    pub email: String,
    pub passwor_hash: String,
    pub user_type: UserType,
}

impl User {
    pub fn can_send(&self) -> bool {
        self.user_type == UserType::Common
    }
}
