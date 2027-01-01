# Korg 01/W Interop

Independent tooling for Korg 01/W disk images, SysEx dumps and MIDI interchange.

## Repository layout

- [`conformance/`](conformance/) - future shared format and round-trip cases.
- [`docs/`](docs/) - published GitHub Pages HTML.
- [`fixtures/`](fixtures/) - disk, SysEx and fixture inventory files.
- [`handoffs/`](handoffs/) - local project planning and progress records.
- [`spec/`](spec/) - format findings and specifications.
- [`src/core/`](src/core/) - Rust format model and native parsing/conversion code.
- [`src/cli/`](src/cli/) - Rust command-line executable.
- [`tests/`](tests/) - integration test documentation.

## Fixture naming

- `*.01w.disk` identifies a 01/W disk-image file.
- `*.01w.syx` identifies a 01/W All Data or All Sequence SysEx dump.

Names preserve the original project labels.

## Scope

The first milestone covers native parsing and serialization, an intermediate logical representation, and MIDI sequence conversion.

The project does not imply an association with Korg. It uses the 01/W format name for descriptive purposes.
