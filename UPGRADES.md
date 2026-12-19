# Upgrades

## message 0.2.0 and loom 1.3.0 — the repository starts, on Signal 18, Ethos Zero 52 and Nexus 0.18

**Where it came from.** The two crates are moved out of `message-nexus`
`353ac02` (branch `notion-message`), where they were `message` 0.1.0 and
`loom` 1.2.0, into a contract repository of their own. Package names are kept,
so a consumer changes only the git URL. Both are rebuilt on the four targets of
Task 82n3 (branch `notion-emission-digest` of each):

| Target | Release | Commit |
|---|---|---|
| E, ethos-zero | 52.0.1 | `ffd49c26c51d53ac1fd7d0cab50c383ac4ac3405` |
| S, signal | 18.0.0 | `1ba7c856c48da8bea78868ddb0026eea5d091a16` |
| N, nexus | 0.18.0 | `b066d9d26f75058f3d38c198036e53c1d1d20a2b` |
| T, translator | 0.14.1 | `e4daca99824ad159e002445e5e28e4db0cfaba0b` (no dependency of these crates; named for the plan) |

datom-codec `f95ddde` and protos `e1d7e96` are the revisions S and N themselves
pin.

**What moves together.** Both generated files are regenerated at E, and the
digests move: the per-file `DIGEST` constants are gone, a type bears
`::signal::Contracted` with its own `CONTRACT_DIGEST`, and `Input` bears
`::signal::Greeting` with `GREETING`. Every consumer takes `message` 0.2.0 and
`loom` 1.3.0 together, on the same S, N and E, or two Signals are in its graph
(signal declares `links = "signal"`). The Message Nexus's public greeting
moves with `message::signal::Input`'s.

| | before (message 0.1.0, loom 1.2.0; signal `f8483cd`, nexus `7708f8f`, E `ab7a180`) | after (message 0.2.0, loom 1.3.0) |
|---|---|---|
| `message::signal::Input`, its greeting | `7413983324309847871` (`message::signal::DIGEST`) | `1242835372505823096` (`<Input as Greeting>::GREETING`) |
| `message::signal::Input`, its own digest | `7413983324309847871` | `-4819069445875530366` (`CONTRACT_DIGEST`) |
| `message::signal::Output`, its own digest | none: only `Input` bore a digest, and it composed `Output`'s in | `-6979333394201024320` (`CONTRACT_DIGEST`) |
| `loom::ThreadName` | `-3130033789758300257` (`loom::DIGEST`, the file's) | `-6458309753396848520` (`CONTRACT_DIGEST`) |

Before, read at message-nexus `353ac02` (`message::signal::DIGEST`,
`loom::DIGEST`); after, read at this repository.

- **`message` 0.2.0** has the signal as `Input`/`Output`, each type of the
  declaration generated with its `Contracted` impl; `Output` composes
  `<::nexus::Unobserved as ::signal::Contracted>::CONTRACT_DIGEST`, so `message`
  names `nexus` 0.18.0.
- **`loom` 1.3.0** has `Domain`, `Faculty`, `Aspect` and `ThreadName`, each
  with its `Contracted` impl; there is no `loom::DIGEST`.
- **Pins.** signal `1ba7c85`, nexus `b066d9d`, ethos-zero `ffd49c2` (flake
  input and the generated-contract checks), datom-codec `f95ddde`, protos
  `e1d7e96`.
