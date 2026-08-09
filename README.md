# Image Tools

A small Rust image manipulation library that also compiles to WebAssembly.

## Examples

Command line examples are included:

```sh
cargo run --example crop -- input.png output.png 10 10 100 100

# mirror across the x axis (top/bottom) and the y axis (left/right)
cargo run --example mirror -- input.png output.png true true
```
