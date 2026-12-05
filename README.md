# Fixed-capacity byte vectors for Makoto

This Kamotsu package ports the byte-vector operations of Rust arrayvec 0.7.8. The caller owns the fixed storage. Create a vector with its capacity, then pass the same backing buffer to each operation. Only the first `len` bytes are initialized vector elements. `try_extend_from_slice` appends a bounded source range in order. An invalid range or insufficient capacity preserves the destination bytes and length. `try_push`, `pop` and `truncate` support incremental construction and reuse. Zero capacity is supported.

The Iroha observer uses these operations when gathering BLS public keys for a certified quorum and when assembling groups that signed the same timeout message.

## Check against Rust

Run the package suite with `kamotsu test --native`. To check all operation outcomes and initialized bytes against Rust arrayvec 0.7.8, run the following from this checkout with the path to a compiled copy of that crate. The seven capacities include empty vectors and Iroha’s 31-seat public-key buffer.

```sh
python3 conformance/compare.py --kamotsu /path/to/kamotsu --rlib /path/to/libarrayvec-HASH.rlib
```

[Apache License 2.0](LICENSE).
