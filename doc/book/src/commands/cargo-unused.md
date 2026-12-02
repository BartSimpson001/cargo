# cargo-unused(1)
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

<dl>

<dt class="option-term" id="option-cargo-unused---fix"><a class="option-anchor" href="#option-cargo-unused---fix"><code>--fix</code></a></dt>
<dd class="option-desc"><p>Remove unused dependencies from <code>Cargo.toml</code>.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---dry-run"><a class="option-anchor" href="#option-cargo-unused---dry-run"><code>--dry-run</code></a></dt>
<dd class="option-desc"><p>Check for unused dependencies without editing <code>Cargo.toml</code>.</p>
</dd>


</dl>

### Package Selection

By default, when no package selection options are given, the packages selected
depend on the selected manifest file (based on the current working directory if
`--manifest-path` is not given). If the manifest is the root of a workspace then
the workspaces default members are selected, otherwise only the package defined
by the manifest will be selected.

The default members of a workspace can be set explicitly with the
`workspace.default-members` key in the root manifest. If this is not set, a
virtual workspace will include all workspace members (equivalent to passing
`--workspace`), and a non-virtual workspace will include only the root crate itself.

<dl>

<dt class="option-term" id="option-cargo-unused--p"><a class="option-anchor" href="#option-cargo-unused--p"><code>-p</code> <em>spec</em>…</a></dt>
<dt class="option-term" id="option-cargo-unused---package"><a class="option-anchor" href="#option-cargo-unused---package"><code>--package</code> <em>spec</em>…</a></dt>
<dd class="option-desc"><p>Inspect only the specified packages. See <a href="cargo-pkgid.html">cargo-pkgid(1)</a> for the
SPEC format. This flag may be specified multiple times and supports common Unix
glob patterns like <code>*</code>, <code>?</code> and <code>[]</code>. However, to avoid your shell accidentally
expanding glob patterns before Cargo handles them, you must use single quotes or
double quotes around each pattern.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---workspace"><a class="option-anchor" href="#option-cargo-unused---workspace"><code>--workspace</code></a></dt>
<dd class="option-desc"><p>Inspect all members in the workspace.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---all"><a class="option-anchor" href="#option-cargo-unused---all"><code>--all</code></a></dt>
<dd class="option-desc"><p>Deprecated alias for <code>--workspace</code>.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---exclude"><a class="option-anchor" href="#option-cargo-unused---exclude"><code>--exclude</code> <em>SPEC</em>…</a></dt>
<dd class="option-desc"><p>Exclude the specified packages. Must be used in conjunction with the
<code>--workspace</code> flag. This flag may be specified multiple times and supports
common Unix glob patterns like <code>*</code>, <code>?</code> and <code>[]</code>. However, to avoid your shell
accidentally expanding glob patterns before Cargo handles them, you must use
single quotes or double quotes around each pattern.</p>
</dd>


</dl>

### Feature Selection

The feature flags allow you to control which features are enabled. When no
feature options are given, the `default` feature is activated for every
selected package.

See [the features documentation](../reference/features.html#command-line-feature-options)
for more details.

<dl>

<dt class="option-term" id="option-cargo-unused--F"><a class="option-anchor" href="#option-cargo-unused--F"><code>-F</code> <em>features</em></a></dt>
<dt class="option-term" id="option-cargo-unused---features"><a class="option-anchor" href="#option-cargo-unused---features"><code>--features</code> <em>features</em></a></dt>
<dd class="option-desc"><p>Space or comma separated list of features to activate. Features of workspace
members may be enabled with <code>package-name/feature-name</code> syntax. This flag may
be specified multiple times, which enables all specified features.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---all-features"><a class="option-anchor" href="#option-cargo-unused---all-features"><code>--all-features</code></a></dt>
<dd class="option-desc"><p>Activate all available features of all selected packages.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---no-default-features"><a class="option-anchor" href="#option-cargo-unused---no-default-features"><code>--no-default-features</code></a></dt>
<dd class="option-desc"><p>Do not activate the <code>default</code> feature of the selected packages.</p>
</dd>


</dl>

### Display Options

<dl>
<dt class="option-term" id="option-cargo-unused--v"><a class="option-anchor" href="#option-cargo-unused--v"><code>-v</code></a></dt>
<dt class="option-term" id="option-cargo-unused---verbose"><a class="option-anchor" href="#option-cargo-unused---verbose"><code>--verbose</code></a></dt>
<dd class="option-desc"><p>Use verbose output. May be specified twice for “very verbose” output which
includes extra output such as dependency warnings and build script output.
May also be specified with the <code>term.verbose</code>
<a href="../reference/config.html">config value</a>.</p>
</dd>


<dt class="option-term" id="option-cargo-unused--q"><a class="option-anchor" href="#option-cargo-unused--q"><code>-q</code></a></dt>
<dt class="option-term" id="option-cargo-unused---quiet"><a class="option-anchor" href="#option-cargo-unused---quiet"><code>--quiet</code></a></dt>
<dd class="option-desc"><p>Do not print cargo log messages.
May also be specified with the <code>term.quiet</code>
<a href="../reference/config.html">config value</a>.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---color"><a class="option-anchor" href="#option-cargo-unused---color"><code>--color</code> <em>when</em></a></dt>
<dd class="option-desc"><p>Control when colored output is used. Valid values:</p>
<ul>
<li><code>auto</code> (default): Automatically detect if color support is available on the
terminal.</li>
<li><code>always</code>: Always display colors.</li>
<li><code>never</code>: Never display colors.</li>
</ul>
<p>May also be specified with the <code>term.color</code>
<a href="../reference/config.html">config value</a>.</p>
</dd>

</dl>

### Manifest Options

<dl>
<dt class="option-term" id="option-cargo-unused---manifest-path"><a class="option-anchor" href="#option-cargo-unused---manifest-path"><code>--manifest-path</code> <em>path</em></a></dt>
<dd class="option-desc"><p>Path to the <code>Cargo.toml</code> file. By default, Cargo searches for the
<code>Cargo.toml</code> file in the current directory or any parent directory.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---locked"><a class="option-anchor" href="#option-cargo-unused---locked"><code>--locked</code></a></dt>
<dd class="option-desc"><p>Asserts that the exact same dependencies and versions are used as when the
existing <code>Cargo.lock</code> file was originally generated. Cargo will exit with an
error when either of the following scenarios arises:</p>
<ul>
<li>The lock file is missing.</li>
<li>Cargo attempted to change the lock file due to a different dependency resolution.</li>
</ul>
<p>It may be used in environments where deterministic builds are desired,
such as in CI pipelines.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---offline"><a class="option-anchor" href="#option-cargo-unused---offline"><code>--offline</code></a></dt>
<dd class="option-desc"><p>Prevents Cargo from accessing the network for any reason. Without this
flag, Cargo will stop with an error if it needs to access the network and
the network is not available. With this flag, Cargo will attempt to
proceed without the network if possible.</p>
<p>Beware that this may result in different dependency resolution than online
mode. Cargo will restrict itself to crates that are downloaded locally, even
if there might be a newer version as indicated in the local copy of the index.
See the <a href="cargo-fetch.html">cargo-fetch(1)</a> command to download dependencies before going
offline.</p>
<p>May also be specified with the <code>net.offline</code> <a href="../reference/config.html">config value</a>.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---frozen"><a class="option-anchor" href="#option-cargo-unused---frozen"><code>--frozen</code></a></dt>
<dd class="option-desc"><p>Equivalent to specifying both <code>--locked</code> and <code>--offline</code>.</p>
</dd>


</dl>

### Common Options

<dl>

<dt class="option-term" id="option-cargo-unused-+toolchain"><a class="option-anchor" href="#option-cargo-unused-+toolchain"><code>+</code><em>toolchain</em></a></dt>
<dd class="option-desc"><p>If Cargo has been installed with rustup, and the first argument to <code>cargo</code>
begins with <code>+</code>, it will be interpreted as a rustup toolchain name (such
as <code>+stable</code> or <code>+nightly</code>).
See the <a href="https://rust-lang.github.io/rustup/overrides.html">rustup documentation</a>
for more information about how toolchain overrides work.</p>
</dd>


<dt class="option-term" id="option-cargo-unused---config"><a class="option-anchor" href="#option-cargo-unused---config"><code>--config</code> <em>KEY=VALUE</em> or <em>PATH</em></a></dt>
<dd class="option-desc"><p>Overrides a Cargo configuration value. The argument should be in TOML syntax of <code>KEY=VALUE</code>,
or provided as a path to an extra configuration file. This flag may be specified multiple times.
See the <a href="../reference/config.html#command-line-overrides">command-line overrides section</a> for more information.</p>
</dd>


<dt class="option-term" id="option-cargo-unused--C"><a class="option-anchor" href="#option-cargo-unused--C"><code>-C</code> <em>PATH</em></a></dt>
<dd class="option-desc"><p>Changes the current working directory before executing any specified operations. This affects
things like where cargo looks by default for the project manifest (<code>Cargo.toml</code>), as well as
the directories searched for discovering <code>.cargo/config.toml</code>, for example. This option must
appear before the command name, for example <code>cargo -C path/to/my-project build</code>.</p>
<p>This option is only available on the <a href="https://doc.rust-lang.org/book/appendix-07-nightly-rust.html">nightly
channel</a> and
requires the <code>-Z unstable-options</code> flag to enable (see
<a href="https://github.com/rust-lang/cargo/issues/10098">#10098</a>).</p>
</dd>


<dt class="option-term" id="option-cargo-unused--h"><a class="option-anchor" href="#option-cargo-unused--h"><code>-h</code></a></dt>
<dt class="option-term" id="option-cargo-unused---help"><a class="option-anchor" href="#option-cargo-unused---help"><code>--help</code></a></dt>
<dd class="option-desc"><p>Prints help information.</p>
</dd>


<dt class="option-term" id="option-cargo-unused--Z"><a class="option-anchor" href="#option-cargo-unused--Z"><code>-Z</code> <em>flag</em></a></dt>
<dd class="option-desc"><p>Unstable (nightly-only) flags to Cargo. Run <code>cargo -Z help</code> for details.</p>
</dd>


</dl>

## ENVIRONMENT

See [the reference](../reference/environment-variables.html) for
details on environment variables that Cargo reads.

## EXIT STATUS

* `0`: Cargo succeeded.
* `101`: Cargo failed to complete.

## EXAMPLES

1. Report unused dependencies in the current package:

        cargo unused

2. Preview which dependencies would be removed from `Cargo.toml`:

        cargo unused --fix --dry-run

3. Remove unused dependencies across all workspace members:

        cargo unused --workspace --fix

## SEE ALSO

[cargo(1)](cargo.html), [cargo-check(1)](cargo-check.html), [cargo-remove(1)](cargo-remove.html)
