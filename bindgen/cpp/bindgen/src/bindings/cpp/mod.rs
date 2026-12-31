pub(crate) mod gen_cpp;

use std::{fmt::Debug, fs};

use anyhow::{Result, bail};
use camino::Utf8Path;
use uniffi_bindgen::{
    BindgenLoader, Component, ComponentInterface,
    interface::{DefaultValue, Literal},
};

use self::gen_cpp::{Bindings, generate_cpp_bindings};

/// A Trait to help render types in a language specific format.
pub trait CodeType: Debug {
    /// The language specific label used to reference this type. This will be used in
    /// method signatures and property declarations.
    fn type_label(&self, ci: &ComponentInterface) -> String;

    /// A representation of this type label that can be used as part of another
    /// identifier. e.g. `read_foo()`, or `FooInternals`.
    ///
    /// This is especially useful when creating specialized objects or methods to deal
    /// with this type only.
    fn canonical_name(&self) -> String;

    fn literal(&self, _literal: &Literal, ci: &ComponentInterface) -> String {
        unimplemented!("Unimplemented for {}", self.type_label(ci))
    }

    fn default_value(&self, default: &DefaultValue, ci: &ComponentInterface) -> String {
        match default {
            DefaultValue::Default => "{}".into(),
            DefaultValue::Literal(literal) => self.literal(literal, ci),
        }
    }

    /// Name of the FfiConverter
    fn ffi_converter_name(&self) -> String {
        format!("FfiConverter{}", self.canonical_name())
    }

    /// A list of imports that are needed if this type is in use.
    /// Classes are imported exactly once.
    #[allow(dead_code)]
    fn imports(&self) -> Option<Vec<String>> {
        None
    }

    /// Function to run at startup
    fn initialization_fn(&self) -> Option<String> {
        None
    }
}

pub(crate) fn write_bindings(
    loader: &BindgenLoader,
    interfaces: Vec<ComponentInterface>,
    out_dir: &Utf8Path,
    filter: Option<&str>,
    overrides: Option<&toml::Table>,
) -> Result<()> {
    let mut components = loader.load_components(interfaces, |_, mut root| {
        if let Some(values) = overrides {
            let table = root
                .as_table_mut()
                .ok_or_else(|| anyhow::anyhow!("Expected a TOML table"))?;
            uniffi_bindgen::merge_toml(table, values.clone())?;
        }
        Ok(match root.get("bindings").and_then(|b| b.get("cpp")) {
            Some(value) => value.clone().try_into()?,
            None => gen_cpp::Config::default(),
        })
    })?;
    if let Some(name) = filter {
        components.retain(|component| component.ci.crate_name() == name);
        if components.is_empty() {
            bail!("No UniFFI metadata for crate {name}");
        }
    }
    fs::create_dir_all(out_dir)?;
    for Component { mut ci, config } in components {
        ci.derive_ffi_funcs()?;
        let Bindings {
            scaffolding_header,
            header,
            source,
        } = generate_cpp_bindings(&ci, &config)?;
        let name = ci.namespace();
        fs::write(
            out_dir.join(format!("{name}_scaffolding.hpp")),
            scaffolding_header,
        )?;
        fs::write(out_dir.join(format!("{name}.hpp")), header)?;
        fs::write(out_dir.join(format!("{name}.cpp")), source)?;
    }
    Ok(())
}
