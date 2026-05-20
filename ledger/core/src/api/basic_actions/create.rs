use std::fmt;
use crate::{enums::InvoiceStatus, structs::invoice::{
    done::Done, pending::Pending
}};

pub enum InvoiceTypes {
    Pending(Pending),
    Done(Done),
}

impl fmt::Display for InvoiceTypes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InvoiceTypes::Pending(pending) => write!(
                f, "Pending:\t{}\t{}\t{}", pending.super_struct.date, pending.super_struct.store, pending.super_struct.amount),
            InvoiceTypes::Done(done) => write!(
                f, "Done:\t{}\t{}\t{}", done.super_struct.date, done.super_struct.store, done.super_struct.amount),
        }
    }
}

pub fn create(date: &str, store: &str, amount: f64, status: InvoiceStatus) -> InvoiceTypes {
    match status {
        InvoiceStatus::PENDING => {
            InvoiceTypes::Pending(Pending::new(date, store, amount))
        },
        InvoiceStatus::DONE => {
            InvoiceTypes::Done(Done::new(date, store, amount))
        },
    }
}