# Data model

Since this is meant to be a program to keep track of personal expenses, the data model should be fairly simple.

## Time

Each purchase is made at a specific point in time. The time of day might be missing or imprecise, while the date is always expected to be precise.

## Store

Each purchase is made in a specific store. The address of the store is registered together with the name of either the store or the chain that the store belongs to. 

## Payment

A purchase can be paid by cash, voucher, card or by some electronic means that hides the card, but still is connected to a specific account.
There can be a multiple of payments for each purchase.
