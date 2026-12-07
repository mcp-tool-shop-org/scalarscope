# scalarscope: how it works

Mapped at 2026-12-07 from commit d8c22d7 by Atlas 1.28.0.

## What this is

A review of two machine-learning runs. The app is the Rust program in rust/, packed as an MSIX for the Microsoft Store; src/ holds the earlier .NET MAUI app the Store copy still runs. (written by a person)

10 parts, mostly C# (181 files), Rust (44), CSS (2), PowerShell (2), TypeScript (2), Astro (1), JavaScript (1), Python (1) and shell (1). Work enters through 11 doors; the busiest is Build and Test, which reaches 4 parts. It deploys a site to GitHub Pages. People run scalarscope. bundle_verify_open, geometry_and_runtrace and open_text are commands built from rust/fuzz (nothing ships them).

## What changed since 2026-12-05 (192c146)

- Coverage now also runs rust/tests/fuzz_corpus_tests.rs.
- OpenSSF Scorecard (.github/workflows/scorecard.yml) is a new door. It starts on a `branch_protection_rule` event; on a schedule (`19 21 * * 4`), Thursday at 21:19 UTC; or by hand. It runs no file this map can see.
- bundle_verify_open (rust/fuzz/Cargo.toml) is a new command. It runs rust/fuzz/fuzz_targets/bundle_verify_open.rs.
- And 2 more changes to doors.
- rust/fuzz/fuzz_targets/bundle_verify_open.rs is now read by rust/fuzz/Cargo.toml.
- rust/fuzz/fuzz_targets/geometry_and_runtrace.rs is now read by rust/fuzz/Cargo.toml.
- rust/fuzz/fuzz_targets/open_text.rs is now read by rust/fuzz/Cargo.toml.
- 8 files added and 24 changed content, across 8 parts.

## What comes in

1. **Build and Test.** On a pull request to main touching 10 paths; on a push to main touching 10 paths; or by hand. Runs packaging/pack.ps1, rust/build.rs and tests/ScalarScope.FixtureTests/ScalarScope.FixtureTests.csproj; builds src/ScalarScope/ScalarScope.csproj and src/VortexKit/VortexKit.csproj; checks rust/src/lib.rs and rust/src/main.rs.
2. **Release.** When a tag matching `v*` is pushed; or by hand. Runs packaging/pack.ps1 and rust/build.rs; builds rust/src/main.rs; checks rust/src/lib.rs.
3. **Coverage.** On a pull request except when only **/*.md, .gitignore or LICENSE change; on a push to main except when only **/*.md, .gitignore or LICENSE change; or by hand. Runs rust/build.rs, rust/src/geometry.rs, rust/src/geometry_deltas.rs and 20 more.
4. **Deploy site to GitHub Pages.** On a push to main touching 2 paths; or by hand. Runs site/astro.config.mjs and site/src/.
5. **Publish to NuGet.** When a release is published; or by hand. Builds src/VortexKit/VortexKit.csproj.
6. **OpenSSF Scorecard.** On a `branch_protection_rule` event; on a schedule (`19 21 * * 4`), Thursday at 21:19 UTC; or by hand. Runs no file this map can see.
7. **bundle_verify_open** (a command built from rust/fuzz, which nothing ships). Runs rust/fuzz/fuzz_targets/bundle_verify_open.rs.
8. **geometry_and_runtrace** (a command built from rust/fuzz, which nothing ships). Runs rust/fuzz/fuzz_targets/geometry_and_runtrace.rs.
9. **live_workbench** (a command people run with `cargo run --example live_workbench`). Runs rust/examples/live_workbench.rs.
10. **open_text** (a command built from rust/fuzz, which nothing ships). Runs rust/fuzz/fuzz_targets/open_text.rs.
11. **scalarscope** (a command people run). Runs rust/src/main.rs.

## What happens through Build and Test

1. The workflow runs packaging/pack.ps1 in packaging, rust/build.rs in rust and tests/ScalarScope.FixtureTests/ScalarScope.FixtureTests.csproj in tests; it builds src/ScalarScope/ScalarScope.csproj and src/VortexKit/VortexKit.csproj in src; it checks rust/src/lib.rs and rust/src/main.rs in rust.

## Who reads the results

Build and Test writes nothing this map can see.

## The other doors

**Release** runs packaging/pack.ps1 and rust/build.rs, checks rust/src/lib.rs, creates a GitHub release, and builds rust/src/main.rs into a binary for Windows and uploads them to the release.

**Coverage** runs rust/build.rs, rust/src/geometry.rs, rust/src/geometry_deltas.rs and 20 more, and uploads coverage to Codecov.

**Deploy site to GitHub Pages** runs site/astro.config.mjs and site/src/, and deploys the site.

**Publish to NuGet** builds src/VortexKit/VortexKit.csproj.

**OpenSSF Scorecard** runs no file this map can see and uploads a SARIF report to code scanning.

**bundle_verify_open** (a command built from rust/fuzz, which nothing ships) runs rust/fuzz/fuzz_targets/bundle_verify_open.rs.

**geometry_and_runtrace** (a command built from rust/fuzz, which nothing ships) runs rust/fuzz/fuzz_targets/geometry_and_runtrace.rs.

**live_workbench** (a command people run with `cargo run --example live_workbench`) runs rust/examples/live_workbench.rs.

**open_text** (a command built from rust/fuzz, which nothing ships) runs rust/fuzz/fuzz_targets/open_text.rs.

**scalarscope** (a command people run) runs rust/src/main.rs.

## What breaks what

- **rust** is imported by no other part and sits on the path of 8 doors.
- **packaging** is imported by no other part and sits on the path of 2 doors.
- **src** is imported by no other part and sits on the path of 2 doors.

packaging and src hold only C# and PowerShell files, which this map does not read, so what uses them cannot be seen.

## What tends to change together

- **rust/src/open.rs** and **rust/tests/review_tests.rs** changed together in 10 of 13 commits, inside the rust part.
- **rust/src/ui.rs** and **rust/src/ui_tests.rs** changed together in 19 of 31 commits, inside the rust part.
- **rust/src/review.rs** and **rust/src/ui.rs** changed together in 18 of 30 commits, inside the rust part.
- **rust/src/review.rs** and **rust/tests/review_tests.rs** changed together in 11 of 22 commits, inside the rust part.
- **rust/src/open.rs** and **rust/tests/edge_tests.rs** changed together in 7 of 14 commits, inside the rust part.

Confidence is low: fewer than 25 source files reach 10 revisions in the window.

Window: 180 days; a pair counts from 3 shared commits, since 8 source files reach 10 revisions; the floor rises to 10 when 25 do.

## What no test touches

Every code part this map reads is imported by at least one test.

packaging and src hold only C# and PowerShell files, which this map does not read, so whether a test touches them cannot be seen.

verify.ps1 runs in no workflow.

verify.sh runs in no workflow.

## Written but never read

No place this map can see is written, so none goes unread.

## Helpers that look duplicated

No two parts export a helper that looks alike.

## Generated, never hand-edited

Nothing in this repository writes to a tracked place this map can see.

## Hand-authored

People write .github/, docs/, the repository root and site/. The data in UI_Reference/ and assets/ is written by no code this map names; 5 writes with paths built at run time may land here.

## Where to start

.github/workflows/build.yml → rust/fuzz/fuzz_targets/bundle_verify_open.rs → rust/src/bundle.rs → rust/src/review.rs → rust/src/open.rs → rust/src/shape.rs → rust/src/stats.rs → rust/src/readings.rs

Read those in order to follow one pull request end to end.

Beside the path, rust/src/open.rs also calls rust/src/milestones.rs, rust/src/knobs.rs, rust/src/runtrace.rs and rust/src/geometry.rs.

## What this map cannot see

- 5 writes and 4 reads use paths built at run time and are not named here.
- 5 writes and 12 reads go to a path their caller passes, not to this repository.
- 2 writes go to a temporary directory, not to this repository.
- 16 files belong to no part: samples/README.md, samples/geometry/composite-teacher.drift.geometry.json, samples/geometry/composite-teacher.geometry.json and 13 more.
- Statistics confidence is low: fewer than 25 source files reach 10 revisions in the window.

Regenerate with `npx --yes @dogfood-lab/atlas map`.
