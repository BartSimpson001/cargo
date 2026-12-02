use crate::command_prelude::*;

use cargo::ops::{self, UnusedOptions};
use clap_complete::ArgValueCandidates;

pub fn cli() -> Command {
    subcommand("unused")
        .about("Find and optionally remove unused dependencies")
        .arg_silent_suggestion()
        .arg_package_spec_no_all(
            "Package(s) to inspect",
            "Inspect all packages in the workspace",
            "Exclude packages from inspection",
            ArgValueCandidates::new(get_ws_member_candidates),
        )
        .arg_features()
        .arg_dry_run("Check for unused dependencies without editing Cargo.toml")
        .arg(flag("fix", "Remove unused dependencies from Cargo.toml"))
        .arg_manifest_path()
        .after_help(color_print::cstr!(
            "Run `<bright-cyan,bold>cargo help unused</>` for more detailed information.\n"
        ))
}

pub fn exec(gctx: &mut GlobalContext, args: &ArgMatches) -> CliResult {
    let ws = args.workspace(gctx)?;
    let compile_options = args.compile_options(
        gctx,
        UserIntent::Check { test: false },
        Some(&ws),
        ProfileChecking::LegacyTestOnly,
    )?;

    let options = UnusedOptions {
        compile_options,
        fix: args.flag("fix"),
        dry_run: args.dry_run(),
    };

    ops::unused(&ws, &options)?;
    Ok(())
}
