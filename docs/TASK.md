# INV-001: Recover the legacy inventory

Build a command-line tool that recovers device records from the supplied exports. The recovered inventory will be compared with the client's reference data. Use the [CRAB format manual](CRAB-FORMAT.txt) and the acceptance criteria below.

The [milestones](MILESTONES.md) distinguish required work from optional stretch goals. Use only Rust's standard library and keep the supplied files unchanged. Include automated tests and instructions for running them. This ticket covers inventory recovery only; database storage and a web application are out of scope.

## Running the tool

```sh
cargo run -- export/
```

The [example export](../examples/inventory.crab) and [expected TSV](../examples/expected.tsv) show a successful import. Run `cargo run -- examples/` to process that export; it should exit with code `0`. The TSV rows may appear in either order.

Accept exactly one directory argument. Search it recursively for inputs. Write recovered devices as TSV to stdout and report problems on stderr at the end.

Exit codes:

- `0`: success, including identical duplicates or a complete, empty export.
- `1`: processing errors or conflicts. Still output any recovered devices.
- `2`: missing or extra arguments. Do not output TSV.

If the supplied path does not exist, cannot be opened, or is not a directory, explain the problem on stderr, print only the TSV header to stdout, and exit with code `1`.

## Inventory fields

Each record uses `BEGIN DEVICE "id"` and `END DEVICE`, with `COMMON` followed by exactly one `DRONE` or `ROVER` section. All listed fields are required; unknown, misplaced, or repeated fields and sections invalidate the record.

`COMMON` (every device):

- `name`: nonblank string.
- `manufacturer`: nonblank string.
- `serial_number`: nonblank string.
- `status`: `"available"`, `"maintenance"`, or `"retired"`.

`DRONE`:

- `model`: nonblank string.
- `battery_capacity_mah`: integer from 1 to 4,294,967,295 (`u32::MAX`).
- `flight_hours`: number, zero or greater.

`ROVER`:

- `drive_type`: `"wheels"` or `"tracks"`.
- `mileage_km`: number, zero or greater.
- `operating_hours`: number, zero or greater.

Store measurements as finite `f64` values. String choices such as `"available"` must match exactly.

For strings and IDs:

- Nonblank: `""` and `"   "` are invalid; `"Northwind"` is valid. IDs follow the same rule.
- Preserve spaces inside quotes: `name = " Northwind "` is valid, including the spaces around the name.
- Case-sensitive IDs: `"dr-001"` and `"DR-001"` identify different devices.
- Only IDs identify devices: two devices may share the name `"Northwind"` or the same serial number without being duplicates.

Check both the CRAB number syntax and the field's rules:

- `battery_capacity_mah = 6000`: valid integer.
- `battery_capacity_mah = 6000.0`: invalid; this field requires integer syntax.
- `flight_hours = 42.5`: valid measurement.
- `flight_hours = -1`: valid number syntax, but hours cannot be negative.
- `flight_hours = 1e3`: invalid; CRAB does not support exponent notation.

## Recovery rules

- Process regular files with the exact extension `.crab`; ignore other files and symbolic links. Unreadable inputs or finding no `.crab` files are errors. Continue with accessible inputs.
- Reject a file if its first nonblank, noncomment line is not `CRAB 1`.
- Reject an invalid record as a whole. Resume at the next syntactically valid `BEGIN DEVICE "id"` line or `END EXPORT`. A new record start abandons any unfinished record. Do not repair data.
- `END EXPORT` stops the import from that file. Unexpected content outside records is an error; it does not remove earlier valid records.
- Missing `END EXPORT` is an error. Keep complete records from a truncated file, but discard any unfinished record. Continue with other files.
- Compare only valid records. Identical duplicates produce one device; any disagreement excludes that ID from the entire result. An invalid copy does not disqualify a valid one. Compare parsed field values. Input order must not change the result.

If two valid records for `dr-001` contain the same values, output the device once. If one says `"available"` and the other says `"maintenance"`, report a conflict and leave that device out. Ignore rejected records when checking for duplicates.

Diagnostics must help users locate and understand rejected records and conflicts. One diagnostic per rejected record is sufficient.

## TSV output

Use this header, with literal tabs between the 12 columns:

```text
id	type	name	manufacturer	serial_number	status	model	battery_capacity_mah	flight_hours	drive_type	mileage_km	operating_hours
```

- Output UTF-8: the header and one line per recovered device. Row order is unrestricted.
- Use `Drone` or `Rover` for `type`. Preserve all field values, without CRAB quotes or escaping. Use Rust's normal numeric display formatting.
- Leave inapplicable fields empty, including the final three columns for drones. Every row must have 12 columns.
- Include the header even when no devices are recovered. No summaries or diagnostics on stdout.
