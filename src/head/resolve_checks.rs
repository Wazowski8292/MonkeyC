use crate::error_handler::error_codes::ErrorCodes;
use crate::head::FileHeader;
use crate::report;
use crate::semantic_analyzer::{TableTypes, TokenType};
use crate::variable_types::Modifire;
use std::collections::{HashMap, HashSet};

pub fn module_stem(file_name: &str) -> &str {
    match file_name.rfind('.') {
        Some(i) if i > 0 => &file_name[..i],
        _ => file_name,
    }
}

pub fn build_module_symbols(headers: &[FileHeader]) -> HashMap<String, HashSet<String>> {
    let mut index: HashMap<String, HashSet<String>> = HashMap::new();
    for header in headers {
        let stem = module_stem(&header.file_name).to_string();
        let names = index.entry(stem).or_default();
        for item in &header.public_modules {
            if let Some(name) = item.get_name() {
                names.insert(name);
            }
        }
    }
    index
}

pub fn build_public_table_map(headers: &[FileHeader]) -> HashMap<String, Vec<TableTypes>> {
    let mut map: HashMap<String, Vec<TableTypes>> = HashMap::new();
    for header in headers {
        map.insert(header.file_name.clone(), header.public_modules.clone());
    }
    map
}

pub fn validate_pending_checks(
    headers: &[FileHeader],
    module_symbols: &HashMap<String, HashSet<String>>,
) {
    let stem_to_file: HashMap<String, &str> = headers
        .iter()
        .map(|h| (module_stem(&h.file_name).to_string(), h.file_name.as_str()))
        .collect();

    for header in headers {
        let mut seen: HashSet<(&str, &str)> = HashSet::new();
        for check in &header.pending_checks {
            if !seen.insert((check.module.as_str(), check.symbol.as_str())) {
                continue;
            }

            let Some(symbols) = module_symbols.get(&check.module) else {
                // Missing or non-.MC files are already reported by FileLoader::validate_dependency.
                let included_in_file = header.modules_needed.iter().any(|inc| module_stem(&inc.file) == check.module);
                if !included_in_file {
                    report!(
                        check.file.clone(),
                        ErrorCodes::ModuleNotFound,
                        check.line,
                        check.column,
                        "Module '{}' not found",
                        check.module
                    );
                }
                continue;
            };

            if !symbols.contains(&check.symbol) {
                let target_file = stem_to_file.get(&check.module).copied().unwrap_or(check.module.as_str());
                report!(
                    check.file.clone(),
                    ErrorCodes::SymbolNotAccessible,
                    check.line,
                    check.column,
                    "{} is not defined, or it is not public, in the corresponding file: {}",
                    check.symbol,
                    target_file
                );
            }
        }
    }
}

#[derive(Clone)]
struct StructEdge {
    target: String,
    file: String,
    line: usize,
    col: usize,
}

/// Detects by-value struct containment cycles across all files.
/// Pointer (`*T`) and reference (`&T`) fields do not contribute to struct size and are skipped.
pub fn check_struct_cycles(headers: &[FileHeader], initial_headers: &[FileHeader]) {
    let mut struct_exists: HashSet<String> = HashSet::new();
    let mut file_struct_names: HashMap<String, HashSet<String>> = HashMap::new();

    for header in headers {
        let stem = module_stem(&header.file_name).to_string();
        let names = file_struct_names.entry(stem.clone()).or_default();
        for entry in &header.table_type {
            if let TableTypes::StructLiteral(s) = entry {
                struct_exists.insert(format!("{}::{}", stem, s.name));
                names.insert(s.name.clone());
            }
        }
    }

    // Map (file, symbol) -> (line, col) from Phase 1 pending checks for accurate cycle diagnostics.
    let mut loc_lookup: HashMap<(&str, &str, &str), (usize, usize)> = HashMap::new();
    for h in initial_headers {
        for pc in &h.pending_checks {
            loc_lookup
                .entry((pc.file.as_str(), pc.module.as_str(), pc.symbol.as_str()))
                .or_insert((pc.line, pc.column));
        }
    }

    let mut graph: HashMap<String, Vec<StructEdge>> = HashMap::new();
    let mut node_file: HashMap<String, String> = HashMap::new();

    for header in headers {
        let stem = module_stem(&header.file_name).to_string();
        for entry in &header.table_type {
            let TableTypes::StructLiteral(s) = entry else { continue };
            let from_key = format!("{}::{}", stem, s.name);
            node_file.insert(from_key.clone(), header.file_name.clone());

            for field in &s.arguments {
                let TableTypes::Variable(v) = field else { continue };
                // Pointer and reference cycles have fixed pointer size and are valid.
                if v.ptr.is_some() {
                    continue;
                }
                let TokenType::StructDef(ref target_name) = v.token_type else { continue };

                let mut targets: Vec<(String, String)> = Vec::new();
                if v.modifire.contains(&Modifire::Imported) {
                    for inc in &header.modules_needed {
                        let dep_stem = module_stem(&inc.file).to_string();
                        if file_struct_names.get(&dep_stem).is_some_and(|set| set.contains(target_name)) {
                            let key = format!("{}::{}", dep_stem, target_name);
                            if struct_exists.contains(&key) {
                                targets.push((dep_stem, key));
                            }
                        }
                    }
                } else {
                    let local_key = format!("{}::{}", stem, target_name);
                    if struct_exists.contains(&local_key) {
                        targets.push((stem.clone(), local_key));
                    }
                }

                for (dep_stem, target_key) in targets {
                    let (line, col) = loc_lookup
                        .get(&(header.file_name.as_str(), dep_stem.as_str(), target_name.as_str()))
                        .copied()
                        .unwrap_or((0, 0));
                    graph.entry(from_key.clone()).or_default().push(StructEdge {
                        target: target_key,
                        file: header.file_name.clone(),
                        line,
                        col,
                    });
                }
            }
        }
    }

    // 0 = unvisited, 1 = visiting, 2 = visited
    let mut color: HashMap<String, u8> = HashMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut reported: HashSet<String> = HashSet::new();

    let mut nodes: Vec<String> = graph.keys().cloned().collect();
    nodes.sort();

    fn dfs(
        node: &str,
        graph: &HashMap<String, Vec<StructEdge>>,
        color: &mut HashMap<String, u8>,
        stack: &mut Vec<String>,
        reported: &mut HashSet<String>,
    ) {
        color.insert(node.to_string(), 1);
        stack.push(node.to_string());

        if let Some(edges) = graph.get(node) {
            for edge in edges {
                let state = color.get(&edge.target).copied().unwrap_or(0);
                if state == 1 {
                    if let Some(pos) = stack.iter().position(|n| n == &edge.target) {
                        let mut cycle = stack[pos..].to_vec();
                        cycle.push(edge.target.clone());
                        let cycle_str = cycle.join(" -> ");
                        if reported.insert(cycle_str.clone()) {
                            report!(
                                edge.file.clone(),
                                ErrorCodes::CyclicStructDefinition,
                                edge.line,
                                edge.col,
                                "By-value struct cycle: {}",
                                cycle_str
                            );
                        }
                    }
                } else if state == 0 {
                    dfs(&edge.target, graph, color, stack, reported);
                }
            }
        }

        stack.pop();
        color.insert(node.to_string(), 2);
    }

    for node in nodes {
        if color.get(&node).copied().unwrap_or(0) == 0 {
            dfs(&node, &graph, &mut color, &mut stack, &mut reported);
        }
    }
}