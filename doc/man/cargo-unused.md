# cargo-unused(1)
{{~*set command="unused"}}
{{~*set actionverb="Inspect"}}

## NAME

cargo-unused --- Find and optionally remove unused dependencies

## SYNOPSIS

`cargo unused` [_options_]

## DESCRIPTION

Check a package or workspace for unused dependencies in `Cargo.toml` and
optionally remove them with `--fix`.

This command reuses Cargo's check compilation pipeline and unused-dependency
analysis to detect unused normal and build dependencies. Dependencies that are
unused in normal targets but still used by tests or development targets are
reported with a note and are not removed automatically.

## OPTIONS

### Unused Options

{{#options}}

{{#option "`--fix`" }}
Remove unused dependencies from `Cargo.toml`.
{{/option}}

{{#option "`--dry-run`" }}
Check for unused dependencies without editing `Cargo.toml`.
{{/option}}

{{/options}}

{{> section-package-selection }}

{{> section-features }}

### Display Options

{{#options}}
{{> options-display }}
{{/options}}

### Manifest Options

{{#options}}
{{> options-manifest-path }}

{{> options-locked }}

{{/options}}

{{> section-options-common }}

{{> section-environment }}

{{> section-exit-status }}

## EXAMPLES

1. Report unused dependencies in the current package:

        cargo unused

2. Preview which dependencies would be removed from `Cargo.toml`:

        cargo unused --fix --dry-run

3. Remove unused dependencies across all workspace members:

        cargo unused --workspace --fix

## SEE ALSO

{{man "cargo" 1}}, {{man "cargo-check" 1}}, {{man "cargo-remove" 1}}
