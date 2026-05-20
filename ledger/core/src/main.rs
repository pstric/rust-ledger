//! File: ledger/core/src/main.rs
use clap::Parser;

use crate::api::basic_actions::create::create;
use crate::enums::InvoiceStatus;

mod api;
mod enums;
mod structs;

use structs::invoice::pending::Pending;
use structs::invoice::done::Done;

/// Simple program for booking

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// first name of user
    #[arg(short, long)]
    first_name: String,

    /// last name of user
    #[arg(short, long)]
    last_name: String,

    /// age of the user
    #[arg(short, long, default_value_t = 1)]
    age: u8,
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args.first_name);
    println!("{:?}", args.last_name);
    println!("{:?}", args.age);

    println!("{}", InvoiceStatus::PENDING);
    println!("{}", InvoiceStatus::DONE);
    let outcome = InvoiceStatus::PENDING.to_string();
    println!("{}", outcome);

    let pending = Pending::new("2026-05-19", "Bilka", 18.50);
    println!("{}", pending.super_struct.date);
    println!("{}", pending.super_struct.store);
    println!("{}", pending.super_struct.amount);
    println!("{}", pending.super_struct.status);

    let done = Done::new("2026-05-19", "Bilka", 18.50);
    println!("{}", done.super_struct.date);
    println!("{}", done.super_struct.store);
    println!("{}", done.super_struct.amount);
    println!("{}", done.super_struct.status);

    let invoice = create("2026-05-19", "Bilka", 18.50, enums::InvoiceStatus::PENDING);
    println!("{}", invoice);
}