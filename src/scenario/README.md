# Scenario definitions

[Scenario](mod.rs) holds companies, ordered phases and shock scales. See [the worked example](../../scenarios/README.md) for units. Parsing rejects unknown fields. Run `validate()` for constraints that the derived schema does not express, such as unique company IDs, nonnegative shock scales and positive phase lengths. Generation always validates first.

Use [World](international.rs) with `Generation::International` to describe reporting currencies and demand across economies. [The worked portfolio](../../docs/research/international.md) explains the units, validation and extra memory limit. In Rust, handle the new generation variant in exhaustive matches.

For [regional factors and account currencies](../../docs/research/regional.md), a Rust literal now needs `World.base_currency`, `Country.regional` and `Currency.regional`. For existing cases set them to `"USD".into()`, `None` and `None`. For manual generator frame literals, `WorldFrame` also has `base_currency` and `regional_z` (empty by default in JSON). The research `execution::Close` has a new `unfilled` map. Old input JSON remains valid.

Each company ID, sector and phase name is limited to 96 UTF-8 bytes. Histories reside in memory. Each history is limited to one million company observations, counting the opening frame. The validator checks the total before simulation. Extreme finite assumptions can still cause numerical overflow during generation, which returns an error.
