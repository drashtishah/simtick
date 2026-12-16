# Scenario definitions

[Scenario](mod.rs) holds companies, ordered phases and shock scales. See [the worked example](../../scenarios/README.md) for units. Parsing rejects unknown fields. Run `validate()` for constraints that the derived schema does not express, such as unique company IDs, nonnegative shock scales and positive phase lengths. Generation always validates first.

Each company ID, sector and phase name is limited to 96 UTF-8 bytes. Histories reside in memory. Each history is limited to one million company observations, counting the opening frame. The validator checks the total before simulation. Extreme finite assumptions can still cause numerical overflow during generation, which returns an error.
