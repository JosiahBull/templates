## Testing Philosphy

Tests for this crate fall into two broad categories:

1. **Static Assertions** - Not everything is possible in a const-time macro so we make use of
`build.rs` scripts to create some files, or some things are defined at compile time. When this isn't
possible we make aggressive assumptions with `.unwrap()` and then validate the failure cases using
these "static assertion" tests.

2. **Usage testing** - These test the crate by passing arguments into it's CLI interface and
ensuring the result is as we expect.

For each test we create a temporary directory and use snapshotting utilities to
compare the directories recursively with an expected state. Snapshots are stored
in [`./snapshots`](./snapshots).
