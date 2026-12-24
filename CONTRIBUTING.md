# Contributing to Riki

Bug reports, fixes and improvements are welcome.

- **Found a bug?** [Open an issue](https://github.com/invocation97/riki/issues/new/choose) with the steps to reproduce it. Remove any real secrets from logs and screenshots first.
- **Found a vulnerability?** Report it privately. See [`SECURITY.md`](SECURITY.md).
- **Planning a larger change?** Open an issue first, so we can agree on the approach before you write it.

## Making a change

1. Fork the repository and follow [Running locally](README.md#running-locally).
2. Make your change on a branch. [`AGENTS.md`](AGENTS.md) describes the project's layout and conventions, for people as well as coding agents.
3. Add or update tests for the behavior you changed.
4. Run the checks that CI runs:

    ```shell
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    npm run types:check
    npm run check
    npm run build    # some Rust tests load the built assets
    cargo test       # needs the database container running
    ```

5. Open a pull request that says what changed and why.

Migrations only go forward. Once a migration is in a release, add a new one instead of editing it.

By contributing, you agree that your work is released under the [MIT license](LICENSE.md).
