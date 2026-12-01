# Check measured resource peaks against budgets

Group supplied measurements by resource, compute each observed peak and report any limit exceeded. The peak remains visible when a later sample drops.

## Input

Provide `limit RESOURCE AMOUNT` once per resource and one or more `sample RESOURCE AMOUNT` rows. Use unsigned integer amounts in consistent units for each resource. Missing evidence and duplicate limits are errors.

## Run

```sh
cargo run --locked < examples/budget.txt
```

Expected stdout:

```text
heap_bytes: peak=256 limit=256 within budget
mailbox_depth: peak=4 limit=3 over budget
```

The sample exits 1 for an over-budget result. A passing report exits 0 and malformed evidence exits 2.

Run the Rust tests with `cargo test --locked`.

## Future work

This pass evaluates supplied samples. Runtime collection, static worst-case analysis and timing certification are future work.

This project covers the scope proposed under `atto-wcet.rs`.

## Input limits

Standard input is limited to 1 MiB.
