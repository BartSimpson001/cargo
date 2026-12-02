 use std::collections::{BTreeMap, HashSet};                                                                                                                                                     
use std::path::PathBuf;                                                                                                                                                                        
                                                                                                                                                                                                
use crate::CargoResult;                                                                                                                                                                        
use crate::compiler::UnusedDependency;                                                                                                                                                         
use crate::diagnostics::rules::unused_dependencies::collect_unused_build_deps;                                                                                                                 
use crate::drop_println;                                                                                                                                                                       
use crate::ops::{self, CompileOptions};                                                                                                                                                        
use crate::workspace::Workspace;                                                                                                                                                               
use crate::workspace::editor::manifest::LocalManifest;                                                                                                                                         
                                                                                                                                                                                                
pub struct UnusedOptions {                                                                                                                                                                     
    pub compile_options: CompileOptions,                                                                                                                                                       
    pub fix: bool,                                                                                                                                                                             
    pub dry_run: bool,                                                                                                                                                                         
}                                                                                                                                                                                              
                                                                                                                                                                                                
pub fn unused(ws: &Workspace<'_>, options: &UnusedOptions) -> CargoResult<()> {                                                                                                                
    let gctx = ws.gctx();                                                                                                                                                                      
                                                                                                                                                                                                
    let mut compile_opts = options.compile_options.clone();                                                                                                                                    
    // Force root units to run rustc so `UnusedExterns` is always emitted.                                                                                                                     
    compile_opts.build_config.force_rebuild = true;                                                                                                                                            
    // Never skip compilation on `--dry-run`, or unused detection won't run.                                                                                                                   
    compile_opts.build_config.dry_run = false;                                                                                                                                                 
                                                                                                                                                                                                
    let compilation = ops::compile(ws, &compile_opts)?;                                                                                                                                        
                                                                                                                                                                                                
    let mut findings = compilation.unused_dependencies;                                                                                                                                        
    for pkg in compile_opts.spec.get_packages(ws)? {                                                                                                                                           
        findings.extend(collect_unused_build_deps(pkg));                                                                                                                                       
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    // Deduplicate by (manifest_path, toml_path) and sort deterministically.                                                                                                                   
    let mut seen = HashSet::new();                                                                                                                                                             
    findings.retain(|item| seen.insert((item.manifest_path.clone(), item.toml_path.clone())));                                                                                                 
    findings.sort_by(|a, b| {                                                                                                                                                                  
        a.pkg_id                                                                                                                                                                               
            .name()                                                                                                                                                                            
            .cmp(&b.pkg_id.name())                                                                                                                                                             
            .then_with(|| a.toml_path.cmp(&b.toml_path))                                                                                                                                       
    });                                                                                                                                                                                        
                                                                                                                                                                                                
    if findings.is_empty() {                                                                                                                                                                   
        gctx.shell().status("Finished", "no unused dependencies found")?;                                                                                                                      
        return Ok(());                                                                                                                                                                         
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    for item in &findings {                                                                                                                                                                    
        let ver = item                                                                                                                                                                         
            .resolved_version                                                                                                                                                                  
            .as_ref()                                                                                                                                                                          
            .map(|v| v.to_string())                                                                                                                                                            
            .unwrap_or_else(|| item.version_req.to_string());                                                                                                                                  
        let note = if item.used_in_dev {                                                                                                                                                       
            " (used in dev/test; move to [dev-dependencies])"                                                                                                                                  
        } else {                                                                                                                                                                               
            ""                                                                                                                                                                                 
        };                                                                                                                                                                                     
        drop_println!(                                                                                                                                                                         
            gctx,                                                                                                                                                                              
            "{}: {} {} ({}){}",                                                                                                                                                                
            item.pkg_id.name(),                                                                                                                                                                
            item.dep_name,                                                                                                                                                                     
            ver,                                                                                                                                                                               
            item.kind.kind_table(),                                                                                                                                                            
            note                                                                                                                                                                               
        );                                                                                                                                                                                     
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    if options.fix {                                                                                                                                                                           
        apply_fixes(ws, &findings, options.dry_run)?;                                                                                                                                          
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    Ok(())                                                                                                                                                                                     
}                                                                                                                                                                                              
                                                                                                                                                                                                
fn apply_fixes(                                                                                                                                                                                
    ws: &Workspace<'_>,                                                                                                                                                                        
    findings: &[UnusedDependency],                                                                                                                                                             
    dry_run: bool,                                                                                                                                                                             
) -> CargoResult<()> {                                                                                                                                                                         
    let gctx = ws.gctx();                                                                                                                                                                      
    let mut by_manifest: BTreeMap<PathBuf, Vec<&UnusedDependency>> = BTreeMap::new();                                                                                                          
    for item in findings {                                                                                                                                                                     
        by_manifest                                                                                                                                                                            
            .entry(item.manifest_path.clone())                                                                                                                                                 
            .or_default()                                                                                                                                                                      
            .push(item);                                                                                                                                                                       
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    for (manifest_path, items) in by_manifest {                                                                                                                                                
        let mut manifest = LocalManifest::try_new(&manifest_path)?;                                                                                                                            
        let mut modified = false;                                                                                                                                                              
                                                                                                                                                                                                
        for item in items {                                                                                                                                                                    
            if item.used_in_dev {                                                                                                                                                              
                gctx.shell().warn(format!(                                                                                                                                                     
                    "skipping `{}` in `{}` because it is used in dev/test targets; move it to `[dev-dependencies]` manually",                                                                  
                    item.dep_name,                                                                                                                                                             
                    manifest_path.display()                                                                                                                                                    
                ))?;                                                                                                                                                                           
                continue;                                                                                                                                                                      
            }                                                                                                                                                                                  
            if item.toml_path.len() < 2 {                                                                                                                                                      
                continue;                                                                                                                                                                      
            }                                                                                                                                                                                  
                                                                                                                                                                                                
            let (dep_table, dep_key) = item.toml_path.split_at(item.toml_path.len() - 1);                                                                                                      
            let dep_name = &dep_key[0];                                                                                                                                                        
            let action = if dry_run { "Would remove" } else { "Removing" };                                                                                                                    
            gctx.shell().status(                                                                                                                                                               
                action,                                                                                                                                                                        
                format!("`{dep_name}` from `{}`", dep_table.join(".")),                                                                                                                        
            )?;                                                                                                                                                                                
                                                                                                                                                                                                
            manifest.remove_from_table(dep_table, dep_name)?;                                                                                                                                  
            modified = true;                                                                                                                                                                   
        }                                                                                                                                                                                      
                                                                                                                                                                                                
        if modified && !dry_run {                                                                                                                                                              
            manifest.write()?;                                                                                                                                                                 
        }                                                                                                                                                                                      
    }                                                                                                                                                                                          
                                                                                                                                                                                                
    Ok(())                                                                                                                                                                                     
}        