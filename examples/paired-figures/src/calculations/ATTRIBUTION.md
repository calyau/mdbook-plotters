# Calculation fixture

`harmonics.toml` is copied byte for byte from Mathscribe commit
`d11eb10090bcd088b8a8013c26255ede0318c147` under its MIT license.

| File | Upstream path under tests/fixtures | SHA-256 |
|---|---|---|
| harmonics.toml | chapter65/calculations/harmonics.toml | aeee4051d5e900c27a7d621877cb4b073186b9a533ed81f298c01731ab3da8b5 |

To reproduce from a local Mathscribe checkout containing that commit, set
`MATHSCRIBE_SOURCE` to its path and run

~~~sh
DEST=$(mktemp -d)
git -C "$MATHSCRIBE_SOURCE" show d11eb10090bcd088b8a8013c26255ede0318c147:tests/fixtures/chapter65/calculations/harmonics.toml > "$DEST/harmonics.toml"
printf '%s  %s\n' aeee4051d5e900c27a7d621877cb4b073186b9a533ed81f298c01731ab3da8b5 "$DEST/harmonics.toml" | shasum -a 256 -c -
~~~

The accompanying `LICENSE` contains the upstream MIT license.
