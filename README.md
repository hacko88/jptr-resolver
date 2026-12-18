# jptr-resolver

Pulling one field out of a JSON report usually means piping through a
general-purpose processor. This tool does the narrow job instead: parse a
document, walk a single pointer, print the addressed value.

## Usage

cargo build --release
./target/release/jptr report.json /items/0/name

Given `{"items": [{"name": "alpha"}]}` the command prints:

"alpha"

## Behaviour

- Empty pointer (`""`) addresses the whole document.
- Tokens are split on `/` and decoded: `~1` becomes `/`, `~0` becomes `~`.
- Object members are looked up exactly; no case folding or coercion.
- Array indices must be plain decimal digits, so `/items/01` is rejected.
- The value is printed as indented JSON with object keys sorted.
- Failures print a single `jptr: ...` line to stderr and exit with status 1.

## Edge cases worth knowing

- A pointer that does not start with `/` is an error, not a relative path.
- Numbers are stored as f64, so very large integers lose precision.
- Strings with surrogate-pair escapes are rejected rather than repaired.
- Duplicate keys in the source document collapse to the last value seen.

## Tests

cargo test
