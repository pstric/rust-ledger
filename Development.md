# Data model

Since this is meant to be a program to keep track of personal expenses, the data model should be fairly simple.

## Time

Each purchase is made at a specific point in time. The time of day might be missing or imprecise, while the date is always expected to be precise.

## Store

Each purchase is made in a specific store. The address of the store is registered together with the name of either the store or the chain that the store belongs to. 

## Payments

A purchase can be paid by cash, voucher, card or by some electronic means that hides the card, but still is connected to a specific account.
There can be a multiple of payments for each purchase.

## Items

A purchase has a list of items, where each item has a name, category, count, price, discount and sum. The name is required, while the category is optional. The count has a default value of 1 and is a non-negative integer. The price is assumed to be in the same currency as the rest of the purchase, and denotes the price of one item. The discount is in the same currency as the item price; it is optional and the default value is zero, and it denotes the discount for one item. The sum is a value that is calculated with this formula: count * ( price - discount ).

## Purchase

The purchase has references to the time, store, payments and items. The total price is calculated as the sum of the sums of each individual item. The total payment is the sum of each payment.
