# Simandoux Water Saturation (Rust)

Public companion for:

https://medium.com/@kyle-t-jones/simandoux-water-saturation-adding-shale-conductivity-with-rust-71b10868a6a5

The Medium article shows Rust inline. This repo is the **exact runnable example**, including the clean-sand limit check against Archie.

## Run

```bash
cargo run
cargo test
```

## What is verified

- Modified Simandoux closed form (`n = 2`)
- Golden value at `(φ=0.20, Rt=5, Vsh=0.40, Rsh=1, Rw=0.05, a=1, m=2)`
- **Clean-sand limit:** when `Vsh = 0`, Simandoux equals Archie exactly
- High shale volumes still return a real finite `Sw`

The fuller petrophysics series that feeds LQCR stays private; this crate stands alone for the article.
