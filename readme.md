
# semprr

[semantic version](https://semver.org/) decoding and encoding.

create a [`SemVer`] from scratch using [`SemVer::new()`], or create one from a string using [`SemVer::decode()`]. encode a version back into a string using [`SemVer::encode()`]. `SemVer` also implements `Ord`, allowing for simple precedence comparing.

```rust
use semprr::SemVer;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let semver = SemVer::decode("1.24.7")?;

    assert_eq!(semver.major(), 1);
    assert_eq!(semver.minor(), 24);
    assert_eq!(semver.patch(), 7);

    let compare = SemVer::decode("1.25.0")?;

    assert!(semver < compare);

	Ok(())
}
```


## no_std

this crate supports `no_std`. disable this crate's default features to turn off the `std` feature.

```toml
semprr = { version = "*", default-features = false }
```

