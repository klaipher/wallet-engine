mod bindings;

use anyhow::{Context, Result, bail};
use camino::Utf8PathBuf;
use clap::Parser;

use bindings::cpp::write_bindings;
use uniffi_bindgen::{BindgenLoader, BindgenPaths, ComponentInterface, GlobalConfig};

struct UdlDirectory(Utf8PathBuf);

impl uniffi_bindgen::BindgenPathsLayer for UdlDirectory {
    fn get_crate_root(&self, _name: &str) -> Option<Utf8PathBuf> {
        Some(self.0.clone())
    }
}

#[derive(Parser)]
struct Args {
    #[clap(long, short)]
    config: Option<Utf8PathBuf>,
    #[clap(long, short)]
    out_dir: Option<Utf8PathBuf>,
    #[clap(long)]
    lib_file: Option<Utf8PathBuf>,
    #[clap(long = "library", conflicts_with_all = ["config", "lib_file"], requires = "out_dir")]
    library_mode: bool,
    #[clap(long = "scaffolding")]
    scaffolding_mode: bool,
    #[clap(long = "crate")]
    crate_name: Option<String>,
    source: Utf8PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.scaffolding_mode {
        bail!("C++ scaffolding generation is not supported");
    }
    let mut paths = BindgenPaths::default();
    let mut overrides = None;
    if args.library_mode {
        paths.add_cargo_metadata_layer(Default::default())?;
    } else {
        let root = uniffi_bindgen::guess_crate_root(&args.source)?;
        paths.add_layer(UdlDirectory(root.to_owned()));
        if let Some(path) = &args.config {
            let text = std::fs::read_to_string(path)?;
            overrides = Some(toml::from_str(&text)?);
        }
    }
    let loader = BindgenLoader::new(paths, GlobalConfig::default());
    let mut interfaces = if !args.library_mode
        && let Some(name) = &args.crate_name
    {
        let udl = std::fs::read_to_string(&args.source)?;
        vec![ComponentInterface::from_webidl(&udl, name)?]
    } else {
        let metadata = loader
            .load_metadata(&args.source)
            .with_context(|| format!("Failed to read UniFFI metadata from {}", args.source))?;
        loader.load_cis(&args.source, metadata)?
    };
    if let Some(library) = &args.lib_file {
        for ci in &mut interfaces {
            uniffi_bindgen::macro_metadata::add_to_ci_from_library(ci, library)?;
        }
    }
    let out_dir = args
        .out_dir
        .as_deref()
        .or_else(|| args.source.parent())
        .context("Missing output directory")?;
    let filter = args.crate_name.as_deref().filter(|_| args.library_mode);
    write_bindings(&loader, interfaces, out_dir, filter, overrides.as_ref())
}
