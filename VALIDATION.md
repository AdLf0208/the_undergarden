# Validation — undergarden 0.2.6

Hosted only: the whole pipeline (fmt, clippy, unit tests, the package twice, the registry check,
the pin-fits probe, the full e2e and the inverted SELFTEST) ran in the author-repo workflow on
`test/github-actions-undergarden` (`AdLf0208/the_undergarden`), dispatched with
`ports/tools/gh-slice.sh`. No local cargo/build/test/e2e ran on the dev host.

| step | result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | 0 warnings |
| `cargo test` | **27 passed**, 0 failed (23 baseline + 4 delta) |
| package, built twice | `BUILD1_SHA256` = `BUILD2_SHA256`, `BUILD_CMP=identical` |
| registry check | `CHECK_EXIT=0` |
| pin fits | `FITS_EXIT=0` — `7ec3f5b  made for` |
| e2e (default leg) | `PASS: undergarden — the level exists, generates the mod's surface, and answers its table` + `EXIT:0` |
| e2e (inverted SELFTEST leg) | `FAIL: SELFTEST expected no virulent_mix, found 223 (selftest, must fail)` + `EXIT:1` |
| carry proof | `python3 tools/carry.py --check` → **377 files** match the mapping from the jar |

## Package

`ports/undergarden/undergarden.hmod` — **0.2.6**, **217,244 B**, SHA-256
`453f29405b795f810d5abacbf9dfbfb959e9b95a1a1828649f2df7115f305830`, 388 entries, deployed by
`gh-slice.sh mirror` from hosted run **50128833207** (`hmod-package-50128833207`, verified against
`package-manifest.txt`). Evidence:
`ports/_shared/evidence/github-actions-probes/undergarden/run-50128833207/`.

## Gates

| gate | result |
|---|---|
| `check-slice.py undergarden --strict` | ok — pin, ladder, both verdicts, notes |
| `check-e2e-logs.py undergarden undergarden-e2e --strict` | logs=8 ok=8 |
| `check-skills.py --notes ports/undergarden --strict` | PASS |
| `check-skills.py --vision ports/undergarden/notes.md` | PASS |
| `check-skills.py --ci ports/undergarden/notes.md` | PASS |
| `verify-sdk-package.py undergarden` | 1/1 package(s) verified |

## Not run

No local build leg (the no-local-build ruling; the port has an author repo). No vision leg
beyond the one hosted `--offscreen` frame the workflow exported and the agent read back before
deleting it.
