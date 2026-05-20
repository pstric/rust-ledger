use super::base::Base;
use super::super::super::enums::InvoiceStatus;

pub struct Pending {
    pub super_struct: Base
}

impl Pending {
    pub fn new (date: &str, store: &str, amount: f64) -> Self {
        let base = Base {
            date: date.to_string(),
            store: store.to_string(),
            amount: amount,
            status: InvoiceStatus::PENDING,
        };
        return Pending{super_struct: base}
    }
}