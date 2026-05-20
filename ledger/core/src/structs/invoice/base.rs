use super::super::super::enums::InvoiceStatus;

pub struct Base {
    pub date: String,
    pub store: String,
    pub amount: f64,
    pub status: InvoiceStatus,
}