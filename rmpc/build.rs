include!("src/config/cli.rs");

use std::{error::Error, fs};

use clap::{Command as ClapCommand, CommandFactory};
use clap_complete::{
    Shell::{Bash, Fish, Zsh},
    generate_to,
};
use clap_mangen::Man;
use vergen_gitcl::{Emitter, GitclBuilder};

static NAME: &str = "rmpc";

fn target_artifact_dir(kind: &str) -> Result<PathBuf, Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().ok_or_else(|| {
        std::io::Error::other("Parent path for CARGO_MANIFEST_DIR does not exist")
    })?;
    Ok(repo_root.join("target").join(kind))
}

fn generate_man_pages(cmd: ClapCommand) -> Result<(), Box<dyn Error>> {
    let out = target_artifact_dir("man")?;
    let mut buffer = Vec::default();

    Man::new(cmd).render(&mut buffer)?;
    fs::create_dir_all(&out)?;
    fs::write(out.join(NAME.to_owned() + ".1"), buffer)?;
    Ok(())
}

fn generate_shell_completions(mut cmd: ClapCommand) -> Result<(), Box<dyn Error>> {
    let out = target_artifact_dir("completions")?;

    std::fs::create_dir_all(&out)?;
    for shell in [Bash, Fish, Zsh] {
        generate_to(shell, &mut cmd, NAME, &out)?;
    }
    Ok(())
}

fn emit_git_info() -> Result<(), Box<dyn Error>> {
    Emitter::default()
        .add_instructions(&GitclBuilder::default().describe(false, false, Some("v*")).build()?)?
        .emit()?;

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut cmd = Args::command();
    cmd.set_bin_name(NAME);

    generate_man_pages(cmd.clone())?;
    generate_shell_completions(cmd)?;

    emit_git_info()?;

    Ok(())
}
