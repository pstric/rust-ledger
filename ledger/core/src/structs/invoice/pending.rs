use super::base::Base;
pub(crate) use super::super::super::enums::InvoiceStatus;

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

// impl fmt::Display for Pending {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         super::base::fmt;
//     }
// }