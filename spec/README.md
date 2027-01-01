# Korg 01/W analysis index

This folder records the read-only analysis of 25 disk images and 22 SysEx files under `Korg01W/`.

## Deliverables

- [format-findings.md](./format-findings.md): confirmed format findings, container structure, conversion assessment and limitations.
- [song-pair-table.md](./song-pair-table.md): 11 original-disk pairs, A/B export mapping and song-title table.
- [SONG_PAIR_TABLE.html](../docs/SONG_PAIR_TABLE.html): navigable HTML table with 01/W and SysEx titles.
- [inventory.json](../fixtures/inventory.json): complete machine-readable fixture inventory and per-slot data.
- [inventory.csv](../fixtures/inventory.csv): same fixture inventory in tabular CSV form.

## Confirmed pair mapping

The 22 ordinary `.01w.disk` files represent two exports from each of 11 original disks:

| Original disk | File A export | File B export |
|---|---|---|
| Espelho | `01 Espelho.01w.disk` | `02 Versoes Espelho.01w.disk` |
| Interzona / FP 25 | `03 Interzona.01w.disk` | `04 FP 25.01w.disk` |
| PMA | `05 PMA - lado A.01w.disk` | `06 PMA - lado B.01w.disk` |
| Branco / Versoes BV | `07 Branco e Vermelho.01w.disk` | `08 Versoes BV.01w.disk` |
| 4A | `09 4A - lado A.01w.disk` | `10 4A - lado B.01w.disk` |
| 1991 / 1992 | `11 1991.01w.disk` | `12 1992.01w.disk` |
| 1993 / 1994 | `13 1993.01w.disk` | `14 1994.01w.disk` |
| 1995 / 1996 | `15 1995.01w.disk` | `16 1996.01w.disk` |
| Salice | `17 Salice - lado A.01w.disk` | `18 Salice - lado B.01w.disk` |
| Aion / Folk AS | `19 Aion - lado A.01w.disk` | `20 Folk AS.01w.disk` |
| Rosencrantz / Synthetica | `21 Rosencrantz P.01w.disk` | `22 Synthetica.01w.disk` |

Each of these 22 pairs has matching 272-byte File-A song headers in its paired SysEx dump.

Disks `40 Fabrica + A432.01w.disk`, `41 Formatada.01w.disk` and `42 Formatada.01w.disk` have no matching SysEx dump in the current collection.

## Per-slot status

The status fields in `fixtures/inventory.json` and `fixtures/inventory.csv` use the All Sequence Data track-address table:

- `present`: at least one of the 17 track addresses differs from `0`, the public empty-song fixture sentinel `2208`, and the pattern-end address;
- `missing`: all 17 track addresses are `0`, `2208`, or the pattern-end address.

Song title and `New Song` do not participate in the base address classification. The 1991–1996 repeated slot 0/slot 9 pattern is recorded separately, with 1994 slot 9 treated as present.

Across the 220 paired SysEx song slots:

| Status | Slots |
|---|---:|
| Present | 195 |
| Missing | 25 |

Across all active disk sequence slots:

| Status | Slots |
|---|---:|
| Present | 205 |
| Missing | 55 |

## Key format findings

- Disk images are raw 720 KB DOS floppy images.
- SysEx dumps are one MIDI System Exclusive message with Korg framing and 7-bit payload packing.
- The 01/W combinations and programmes share substantial fixed 128-byte and 172-byte block overlap with the decoded SysEx payload.
- All 22 paired dumps have 10 exact 272-byte disk/SysEx File-A song headers.
- Espelho and 1991 have substantial sequencer event-data overlap.
- Synthetica has much less exact sequencer event-data overlap.
- The 01/W and SysEx representations can support record-level conversion, but complete lossless conversion needs verified sequence dump address rules.

## External resource worth keeping

The public project [symb1ant/korg-01w-wavestation-editor](https://github.com/symb1ant/korg-01w-wavestation-editor) is not in the local manual folder. It contains a real [empty-song.syx](https://github.com/symb1ant/korg-01w-wavestation-editor/blob/main/Fixtures/empty-song.syx) fixture and `SequenceDump`/`Song` parsing code. The fixture established address sentinel `2208` for the occupancy classification.
