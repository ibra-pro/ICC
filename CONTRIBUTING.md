# Contributing

1. Discuss substantial changes in an issue before opening a large pull request.
2. Keep platform-specific code behind `cfg(windows)` and provider traits.
3. Do not add automatic destructive cleanup. Every deletion feature must have a preview, allowlist, confirmation and tests.
4. Do not add tight polling loops. Sampling must be timer-driven and adaptive.
5. Add tests for parsers, state transitions and cleanup path validation.
6. Preserve upstream notices for vendored code and document new dependencies.
7. Verify Arabic RTL and English LTR layouts when changing UI components.

By submitting a contribution, you agree that it is offered under the repository's GPL-3.0-or-later license.
