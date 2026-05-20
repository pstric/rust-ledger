use std::fmt;

use super::super::super::enums::InvoiceStatus;

pub struct Base {
    pub date: String,
    pub store: String,
    pub amount: f64,
    pub status: InvoiceStatus,
}

impl fmt::Display for Base {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.status {
            InvoiceStatus::PENDING => write!(f, "Pending: {}\t{}\t{}", self.date, self.store, self.amount),
            InvoiceStatus::DONE => write!(f, "Done: {}\t{}\t{}", self.date, self.store, self.amount),
        }
    }
}