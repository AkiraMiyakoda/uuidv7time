# uuidv7time

A simple command-line utility written in Rust to extract timestamps from UUIDv7 identifiers.

UUIDv7 stores a 48-bit Unix timestamp in milliseconds. This utility extracts the timestamp and displays it in a human-readable or machine-readable format.

## Features

- Local time output by default
- UTC time output
- Unix timestamp with millisecond precision
- Raw 48-bit timestamp extraction
- UUIDv7 validation

## Installation

Build and install from the source directory:

```sh
cargo install --path . --locked
```

## Usage

```text
Extract timestamp from UUIDv7

Usage: uuidv7time [OPTIONS] <UUID>

Arguments:
  <UUID>  `UUIDv7` to extract timestamp from

Options:
      --utc      Print timestamp in UTC
      --unix     Print Unix timestamp in seconds with millisecond precision
      --raw      Print raw 48-bit timestamp in milliseconds since Unix epoch
  -h, --help     Print help
  -V, --version  Print version
```

The `--utc`, `--unix`, and `--raw` options are mutually exclusive.

## Examples

### Local time

```sh
uuidv7time 017f22e2-79b0-7cc3-98c4-dc0c0c07398f
```

```text
2022-02-22 23:22:22.000 +09:00
```

The output depends on the system's local time zone. The example above uses Japan Standard Time (JST).

### UTC

```sh
uuidv7time --utc 017f22e2-79b0-7cc3-98c4-dc0c0c07398f
```

```text
2022-02-22 14:22:22.000 +00:00
```

### Unix timestamp (seconds)

```sh
uuidv7time --unix 017f22e2-79b0-7cc3-98c4-dc0c0c07398f
```

```text
1645539742.000
```

### Raw timestamp (milliseconds)

```sh
uuidv7time --raw 017f22e2-79b0-7cc3-98c4-dc0c0c07398f
```

```text
1645539742000
```

## Specification

UUIDv7 is defined in [RFC 9562, Section 5.7](https://www.rfc-editor.org/rfc/rfc9562.html#section-5.7).

## License

This project is licensed under the [MIT License](LICENSE).
