#[derive(Debug, PartialEq)]
pub enum InvoiceStatus {
    PENDING,
    DONE,
}

use std::fmt;

impl fmt::Display for InvoiceStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            &Self::PENDING => {write!(f, "PENDING")},
            &Self::DONE => {write!(f, "DONE")},
        }
    }
}