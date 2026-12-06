//! The engine's functional core: pure geometry over values and buffers handed to it
//! (ARCH-one-workspace-per-example).

#![cfg_attr(
    test,
    allow(
        clippy::cast_possible_truncation,
        reason = "test code narrows the fixtures it builds; the lint holds the code that ships"
    ),
    allow(
        clippy::disallowed_methods,
        reason = "an oracle measures with `hypot`, which owes nothing to the engine's `length`"
    )
)]

pub mod content;
pub mod geometry;
pub mod graph;
pub mod shape;
mod spatial;
pub mod stroke;

#[cfg(test)]
mod tests {
    /// The source of the crate root, of each public module but `shape`, whose own test holds its
    /// public functions and constants, and of each module of `graph`, whose methods of `Graph`
    /// and re-exports reach out of the crate, each with the path a caller outside the crate names
    /// a free function or a constant of it by and its file.
    const SOURCES: [(&str, &str, &str); 17] = [
        ("crate", "lib.rs", include_str!("lib.rs")),
        ("content", "content.rs", include_str!("content.rs")),
        ("geometry", "geometry.rs", include_str!("geometry.rs")),
        ("stroke", "stroke.rs", include_str!("stroke.rs")),
        ("graph", "graph.rs", include_str!("graph.rs")),
        (
            "graph",
            "graph/borders.rs",
            include_str!("graph/borders.rs"),
        ),
        ("graph", "graph/budget.rs", include_str!("graph/budget.rs")),
        (
            "graph",
            "graph/containers.rs",
            include_str!("graph/containers.rs"),
        ),
        ("graph", "graph/edges.rs", include_str!("graph/edges.rs")),
        ("graph", "graph/hit.rs", include_str!("graph/hit.rs")),
        ("graph", "graph/index.rs", include_str!("graph/index.rs")),
        ("graph", "graph/labels.rs", include_str!("graph/labels.rs")),
        ("graph", "graph/nodes.rs", include_str!("graph/nodes.rs")),
        ("graph", "graph/query.rs", include_str!("graph/query.rs")),
        (
            "graph",
            "graph/regions.rs",
            include_str!("graph/regions.rs"),
        ),
        ("graph", "graph/resize.rs", include_str!("graph/resize.rs")),
        ("graph", "graph/slots.rs", include_str!("graph/slots.rs")),
    ];

    /// The public functions and constants of the modules of `SOURCES` that code under
    /// crates/engine-wasm/src calls or names, each with a file of the bridge crate that does.
    const BRIDGE: [&str; 91] = [
        "Font::new",                // lib.rs
        "Fonts::of",                // lib.rs
        "Fonts::set",               // lib.rs
        "Element::text",            // graph_data/content/node_content.rs
        "content::padded",          // graph_data/content/check.rs
        "content::natural",         // graph_data/content/layout.rs
        "content::cut",             // lib.rs
        "content::lay_out",         // graph_data/content/layout.rs
        "content::bar",             // kept/drawn.rs
        "content::metric_parts",    // kept/drawn.rs
        "content::drawn_at",        // lib.rs
        "content::element_at",      // graph_data/content/layout.rs
        "Point::new",               // lib.rs
        "Rect::new",                // lib.rs
        "End::edge",                // graph_data/checks.rs
        "graph::slot",              // graph_data/problem.rs
        "Graph::new",               // graph_data/load.rs
        "Graph::loaded",            // graph_data/load.rs
        "Graph::positions",         // graph_data/load.rs
        "Graph::place_of",          // graph_data/update.rs
        "Graph::is_border",         // graph_data/load.rs
        "Graph::attach",            // graph_data/borders.rs
        "Graph::set_place",         // graph_data/update.rs
        "Graph::slide_kept",        // lib.rs
        "Graph::ride_with",         // graph_data/borders.rs
        "Graph::may_ride",          // graph_data/load.rs
        "Graph::leader_of",         // graph_data/update.rs
        "Graph::companions",        // lib.rs
        "Graph::border_laid",       // graph_data/borders.rs
        "Graph::companions_laid",   // graph_data/update.rs
        "Nesting::check",           // graph_data/load.rs
        "Nesting::world",           // graph_data/load.rs
        "Graph::is_container",      // graph_data/load.rs
        "Graph::container",         // lib.rs
        "Graph::removal",           // lib.rs
        "Graph::move_into",         // lib.rs
        "Graph::container_at",      // lib.rs
        "Graph::edges_in_use",      // graph_data/edit.rs
        "Graph::edge_removal",      // lib.rs
        "Graph::edges_at",          // lib.rs
        "Graph::add_edge",          // graph_data/edit.rs
        "Graph::edge",              // graph_data/edit.rs
        "Graph::update_edge",       // graph_data/edit.rs
        "Graph::remove_edges",      // lib.rs
        "Graph::edge_ends",         // lib.rs
        "Graph::hit_at",            // lib.rs
        "Graph::set_label_size",    // lib.rs
        "Graph::label_point",       // lib.rs
        "Graph::move_label",        // lib.rs
        "Graph::nodes_in_use",      // graph_data/load.rs
        "Graph::holds_node",        // graph_data/load.rs
        "Graph::add_node_in",       // graph_data/load.rs
        "Graph::remove_nodes",      // lib.rs
        "Graph::translate",         // lib.rs
        "Graph::place",             // lib.rs
        "Graph::sizes",             // graph_data/load.rs
        "Graph::shape",             // graph_data/update.rs
        "Graph::outline",           // graph_data/update.rs
        "Graph::set_outline",       // graph_data/load.rs
        "Graph::set_shape",         // graph_data/load.rs
        "Graph::query",             // lib.rs
        "Graph::mesh_at",           // lib.rs
        "Axis::index",              // graph_data/load.rs
        "Graph::is_region",         // graph_data/update.rs
        "Graph::divided",           // graph_data/update.rs
        "Graph::holds_regions",     // graph_data/load.rs
        "Graph::regions_of",        // graph_data/update.rs
        "Graph::divide",            // graph_data/load.rs
        "Graph::region_size",       // lib.rs
        "Graph::top",               // graph_data/regions.rs, a test
        "Graph::laid_out",          // graph_data/update.rs
        "Graph::laid_out_load",     // graph_data/load.rs
        "Graph::move_line",         // lib.rs
        "Graph::set_sizing",        // graph_data/load.rs
        "Graph::given_height",      // graph_data/update.rs
        "Graph::index_builds",      // lib.rs
        "Graph::is_resizable",      // graph_data/update.rs
        "Graph::set_content",       // graph_data/load.rs
        "Graph::resize",            // lib.rs
        "Mesh::clear",              // lib.rs
        "graph::divided_layout",    // graph_data/regions.rs
        "graph::height_of_node",    // graph_data/checks.rs
        "content::PADDING_X",       // lib.rs
        "content::BADGE_PADDING_X", // lib.rs
        "content::BADGE_PADDING_Y", // lib.rs
        "content::MAX_METRIC",      // properties.rs, a test
        "content::ELLIPSIS",        // kept/drawn.rs
        "geometry::WORLD_LIMIT",    // graph_data/load.rs
        "stroke::MESH_BUDGET",      // lib.rs, a test
        "graph::CANVAS",            // graph_data/load.rs
        "graph::BAND",              // lib.rs
    ];

    /// The files of modules that `SOURCES` leaves out, each for its reason: `shape`'s own test
    /// holds its public functions and constants, and `spatial` is private, so that a re-export of
    /// anything of it fails as one of a file not read.
    const UNREAD: [&str; 2] = ["shape.rs", "spatial.rs"];

    /// The lines of `source` outside an item under `#[cfg(test)]`. An item whose first line ends
    /// in `;`, `,`, or `}`, a statement, a field, a module in a file of its own, or an empty
    /// function, is that line. Any other, a block, a module, an impl, a function, a `use` list, or
    /// an array, runs to its closing line, the first line back at the attribute's indentation
    /// that is no comment, no attribute, and no part of a function's signature (`) -> T {`,
    /// `) where`, `where`, `{`): `}`, `};`, `]`, `];`, `)`, or `);`. Another line there, or an
    /// item that never closes, fails rather than skip past shipped code.
    pub(super) fn shipped(source: &str) -> Vec<&str> {
        const CLOSING: [&str; 6] = ["}", "};", "]", "];", ")", ");"];
        let mut lines = Vec::new();
        // The indentation of the `#[cfg(test)]` before the next item, and of the test item being
        // skipped.
        let mut test_attribute: Option<&str> = None;
        let mut test_item: Option<&str> = None;
        for line in source.lines() {
            let item = line.trim_start();
            let indent = &line[..line.len() - item.len()];
            if let Some(attribute) = test_item {
                let signature = item.starts_with(") ") || item == "where" || item == "{";
                if indent != attribute || item.is_empty() || item.starts_with("//") || signature {
                    continue;
                }
                assert!(
                    CLOSING.contains(&item),
                    "an item under #[cfg(test)] closes in a form this test does not read: {line:?}"
                );
                test_item = None;
            } else if item == "#[cfg(test)]" {
                test_attribute = Some(indent);
            } else if let Some(attribute) = test_attribute.take() {
                if item.starts_with("#[") {
                    test_attribute = Some(attribute);
                } else if !line.ends_with([';', ',', '}']) {
                    test_item = Some(attribute);
                }
            } else {
                lines.push(line);
            }
        }
        assert!(
            test_item.is_none(),
            "an item under #[cfg(test)] does not close"
        );
        lines
    }

    /// What the `shipped` lines of one file declare.
    #[derive(Default)]
    struct Declared {
        /// Its public functions and constants: a method or an associated constant as its type's
        /// (`Graph::add_edge`), a free one by its module (`graph::slot`).
        items: Vec<String>,
        /// Its public types, out of the rule's scope, which a re-export may name.
        types: Vec<String>,
        /// What it re-exports publicly: the file of the module a name comes from, and the name.
        uses: Vec<(String, String)>,
        /// The modules it declares in files of their own, by file, of any visibility.
        modules: Vec<String>,
    }

    /// The kinds of a declaration after `pub `.
    pub(super) enum Public<'a> {
        Item(&'a str),
        Type(&'a str),
        Use,
    }

    /// What a declaration that follows `pub ` declares. One in a form this test does not read, a
    /// `static`, a `trait`, or a macro among them, fails, naming the line, rather than drop out of
    /// the count.
    pub(super) fn classify<'a>(rest: &'a str, line: &str) -> Public<'a> {
        let constant = rest
            .strip_prefix("const ")
            .and_then(|rest| rest.split_once(':'))
            .map(|(name, _)| name)
            .filter(|name| !name.contains(' '));
        if let Some(name) = constant {
            return Public::Item(name);
        }
        if let Some(rest) = rest
            .strip_prefix("const fn ")
            .or_else(|| rest.strip_prefix("fn "))
        {
            return Public::Item(rest.split(['(', '<']).next().unwrap());
        }
        if let Some(rest) = ["struct ", "enum ", "type "]
            .into_iter()
            .find_map(|kind| rest.strip_prefix(kind))
        {
            return Public::Type(rest.split(['<', ' ', '{', ';', '(', '=']).next().unwrap());
        }
        if rest.starts_with("use ") {
            return Public::Use;
        }
        panic!("a public declaration this test does not read: {line:?}");
    }

    /// The names a `use` statement of the module whose submodules lie under `dir` re-exports,
    /// each with the file of the module it comes from. A glob, a nested list, or a path from
    /// `crate`, `super`, or `self` fails rather than go unresolved.
    fn reexported(dir: &str, statement: &str) -> Vec<(String, String)> {
        let path = statement
            .trim_start_matches("use ")
            .trim_end_matches(';')
            .trim();
        assert!(
            !path.contains('*')
                && path.matches('{').count() <= 1
                && !["crate::", "super::", "self::"]
                    .iter()
                    .any(|root| path.starts_with(root)),
            "a re-export this test does not read: {statement:?}"
        );
        let (module, names) = match path.split_once('{') {
            Some((module, list)) => (module, list.trim_end_matches('}')),
            None => path
                .rsplit_once("::")
                .map_or(("", path), |(module, name)| (module, name)),
        };
        let file = format!(
            "{dir}{}.rs",
            module.trim_end_matches("::").replace("::", "/")
        );
        names
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(|name| (file.clone(), name.split(" as ").next().unwrap().to_owned()))
            .collect()
    }

    /// The modules a line declares: a module in a file of its own, of any visibility, by its
    /// file under `dir`. A module declared inline, or within another item, fails, since its
    /// items would go unread.
    pub(super) fn module_of(dir: &str, line: &str) -> Option<String> {
        let item = line.trim_start();
        let unscoped = ["pub(crate) ", "pub(super) ", "pub "]
            .into_iter()
            .find_map(|visibility| item.strip_prefix(visibility))
            .unwrap_or(item);
        let name = unscoped.strip_prefix("mod ")?;
        let name = name.strip_suffix(';').filter(|_| line == item);
        let name = name.unwrap_or_else(|| panic!("a module this test does not read: {line:?}"));
        Some(format!("{dir}{name}.rs"))
    }

    /// What the `shipped` lines of `source`, the file `file` of `module`, declare.
    fn declared(module: &str, file: &str, source: &str) -> Declared {
        let stem = file.trim_end_matches(".rs");
        let dir = if stem == "lib" {
            String::new()
        } else {
            format!("{stem}/")
        };
        let mut found = Declared::default();
        let mut owner = String::new();
        let mut statement: Option<String> = None;
        for line in shipped(source) {
            if let Some(mut text) = statement.take() {
                text = format!("{text} {}", line.trim());
                statement = Some(text);
            } else if let Some(file) = module_of(&dir, line) {
                found.modules.push(file);
            } else if let Some(header) = line.strip_prefix("impl ") {
                let ty = header.rsplit(" for ").next().unwrap();
                owner = ty.split(['<', ' ', '{']).next().unwrap().to_owned();
            } else if line == "}" {
                owner.clear();
            } else {
                assert!(
                    !line.starts_with("impl<"),
                    "a generic impl this test does not read: {line:?}"
                );
                let (method, rest) = match line.strip_prefix("    ") {
                    Some(rest) if !owner.is_empty() && !rest.starts_with(' ') => (true, rest),
                    _ if line.starts_with(' ') => continue,
                    _ => (false, line),
                };
                let Some(rest) = rest.strip_prefix("pub ") else {
                    continue;
                };
                match classify(rest, line) {
                    Public::Item(name) if method => found.items.push(format!("{owner}::{name}")),
                    Public::Item(name) => found.items.push(format!("{module}::{name}")),
                    Public::Type(name) => found.types.push(name.to_owned()),
                    Public::Use => statement = Some(rest.to_owned()),
                }
            }
            if let Some(text) = statement.take_if(|text| text.ends_with(';')) {
                found.uses.extend(reexported(&dir, &text));
            }
        }
        assert!(statement.is_none(), "{file} ends within a re-export");
        found
    }

    /// What each file of `SOURCES` declares, with its file.
    fn read() -> Vec<(&'static str, Declared)> {
        SOURCES
            .iter()
            .map(|(module, file, source)| (*file, declared(module, file, source)))
            .collect()
    }

    #[test]
    fn the_public_functions_and_constants_of_the_crate_are_those_the_bridge_uses() {
        // Decides no ADR clause and no criterion: it guards the rule of docs/ARCHITECTURE.md,
        // *Engine*, that only what the bridge uses is public, which no ADR decides; `shape`'s own
        // test holds its part. A change that makes the bridge call or name another adds it to
        // `BRIDGE`, and one that stops makes it `pub(crate)` or removes it.
        let read = read();
        let public: Vec<&String> = read.iter().flat_map(|(_, found)| &found.items).collect();
        assert!(!public.is_empty());
        // A re-export names a public type, function, or constant of a file read, so that nothing
        // reaches out of the crate past the count.
        for (file, name) in read.iter().flat_map(|(_, found)| &found.uses) {
            let from = read.iter().find(|(read, _)| read == file);
            let declares = from.is_some_and(|(_, found)| {
                found.types.contains(name)
                    || found.items.iter().any(|item| {
                        item.rsplit_once("::").is_some_and(|(owner, item)| {
                            item == name && owner.starts_with(char::is_lowercase)
                        })
                    })
            });
            assert!(
                declares,
                "a re-export of {name} from {file}, which declares it public in no file read"
            );
        }
        let extra: Vec<&&String> = public
            .iter()
            .filter(|name| !BRIDGE.contains(&name.as_str()))
            .collect();
        let missing: Vec<&&str> = BRIDGE
            .iter()
            .filter(|name| !public.iter().any(|p| p == *name))
            .collect();
        assert!(
            extra.is_empty() && missing.is_empty(),
            "public but not used by the bridge: {extra:?}; used by the bridge but not public: {missing:?}"
        );
    }

    #[test]
    fn every_module_that_reaches_out_of_the_crate_is_read() {
        // Every module a file read declares in a file of its own, of any visibility and not under
        // `#[cfg(test)]`, is read or left out by `UNREAD` for its reason, so that a new one is
        // not left unread.
        let modules: Vec<String> = read()
            .into_iter()
            .flat_map(|(_, found)| found.modules)
            .collect();
        assert!(modules.len() > 4, "{modules:?}");
        for file in &modules {
            assert!(
                SOURCES.iter().any(|(_, read, _)| read == file) || UNREAD.contains(&file.as_str()),
                "{file} is not read"
            );
        }
    }
}
