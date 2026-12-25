#!/usr/bin/env bash
#
# Structural test of the shape of the code (ARCH-one-workspace-per-example), of how the scene draws
# (REN-virtualized-nested-scene, REN-webgl2-or-canvas-fallback), and of the boundaries between
# modules (rule 6).
# Verifies: REN-virtualized-nested-scene, REN-webgl2-or-canvas-fallback
# Verifies: ARCH-one-workspace-per-example
# Verifies: G-12
#
# ARCH-one-workspace-per-example builds Comb as a functional core of pure Rust and a TypeScript
# shell whose only door to the engine is its bridge; REN-virtualized-nested-scene draws every text
# as BitmapText and the edges as one mesh. This check reads the tree and fails on what would break
# that shape:
#
#   1. Core: the core crate crates/engine depends on no crate that reaches the browser, the clock,
#      randomness, or I/O — wasm-bindgen, js-sys, web-sys, getrandom, serde-wasm-bindgen. Its
#      Cargo.toml names none of them, as a key, quoted or not, as a table header, or as the
#      `package` a key renames; and where Cargo.lock exists, it resolves the crate the core's
#      Cargo.toml names, and none is among the packages it resolves for it, however indirectly.
#   2. Bridge: no source file outside packages/comb/src/bridge/ imports from the WebAssembly
#      package, any module path under wasm/ whose name starts with `engine`, by import, re-export,
#      dynamic import, or require, in quotes or backticks.
#   3. Render: the render layer sees the state without its actions (GraphView), so the type
#      checker refuses a write. Its files name neither GraphState, GraphStore, nor the store's
#      getState, setState, or subscribe.
#   4. Examples: no file under examples/ imports a path inside the library: only the package's
#      entries `comb` and `comb/testing`, and the engine file it exports as `comb/engine.wasm`,
#      bare or as a URL with Vite's `?url` (API-host-hands-comb-engine), never another `comb/...`, a
#      path through
#      node_modules/comb/, or into packages/comb. And no example imports another
#      (ARCH-one-workspace-per-example):
#      no file under examples/<name>/ imports, by a relative path, a file under another
#      directory of examples/, or another example by the package name its package.json gives.
#   5. Drawing: no file of the render layer names PixiJS's Text, HTMLText, or SplitText, which
#      redraw a canvas and upload a texture on every change; and the edges layer,
#      packages/comb/src/render/edges.ts, which exists wherever the render layer does, names no
#      Graphics, so no edge is drawn by one. Its Canvas 2D fallback (REN-webgl2-or-canvas-fallback),
#      packages/comb/src/render/edges-canvas.ts, where it exists, names Graphics only in import
#      statements, on one line or several, never renamed with `as`, and on exactly one line that
#      declares a readonly class field `= new Graphics()`: one drawing, made with the layer, never
#      in a loop over edges or triangles. What text cannot decide is left to review: a class with
#      that one field created once per edge, or a Graphics made by a factory in another file.
#   6. Boundaries: no module of a row's files imports a module of the row's forbidden set, but for
#      the names the row admits; the rows stand in a table before the rule's code. One reader reads
#      every relative module specifier of a file: an import of names, a namespace, a default, or
#      for its side effects, a type-only import, a re-export, a dynamic import, and a require, in
#      quotes or backticks, with or without an extension, on one line or several. It resolves the
#      specifier to a module path, a file's path without its extension. The render layer imports
#      nothing from interaction/, the check's own rule, which no ADR decides and
#      docs/ARCHITECTURE.md (*Holding the shape*) describes; a name interaction exports that
#      reaches render re-exported through `comb` or `../api` is out of its reach. No gesture
#      imports another gesture's module, the check's own rule too, which no ADR decides. The UML
#      example keeps each diagram's module to itself (G-12). A row whose files match none fails,
#      naming the row. Its findings end in a key, `[structure/boundary:imports]` or
#      `[structure/boundary:unread]`, and scripts/fixtures/check-structure.txt holds its cases.
#
# Source files are .ts, .tsx, .mts, .cts, .js, .jsx, .mjs, and .cjs; test files are read like any
# other. Dependencies (node_modules/) and the library's generated directories
# (packages/comb/wasm/ and packages/comb/dist/) are not read. Pure bash + coreutils/grep/awk/find.
# Usage:
#     scripts/check-structure.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-structure.sh passes fixtures.
# Exit code 0 when the check passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-structure.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"
cd "$ROOT" || exit 1

problems=()

# sources <dir> — the source files under a directory, without dependencies or generated output.
sources() {
  [[ -d "$1" ]] || return 0
  find "$1" -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.mts' -o -name '*.cts' \
    -o -name '*.js' -o -name '*.jsx' -o -name '*.mjs' -o -name '*.cjs' \) \
    -not -path '*/node_modules/*' -not -path 'packages/comb/wasm/*' \
    -not -path 'packages/comb/dist/*' | sort
}

# report <file> <pattern> <message> [allowed] — one problem per match of the pattern that is not,
# as a whole, a match of the allowed pattern; each match is judged on its own, so an allowed
# import does not hide a forbidden one on the same line.
report() {
  local hit
  while IFS= read -r hit; do
    problems+=("$1:${hit%%:*}: $3")
  done < <(grep -noE "$2" "$1" | { if [[ -n "${4:-}" ]]; then grep -vE "^[0-9]+:($4)$"; else cat; fi; })
}

# The quotes a module specifier stands in, and what may stand between them.
quote="[\"'\`]"
inside="[^\"'\`]"
# An import, re-export, dynamic import, or require of a module specifier, a comment allowed before
# the string.
specifier="(from|import|require)[[:space:]]*\(?[[:space:]]*(/\*([^*]|\*[^/])*\*/[[:space:]]*)?$quote"

# 1. Core
forbidden='wasm-bindgen|js-sys|web-sys|getrandom|serde-wasm-bindgen'
q="[\"']?"
core="crates/engine/Cargo.toml"
if [[ -f "$core" ]]; then
  report "$core" \
    "^[[:space:]]*$q($forbidden)${q}[[:space:]]*[=.]|^[[:space:]]*\[[^]]*dependencies\.$q($forbidden)${q}[[:space:]]*\]|package[[:space:]]*=[[:space:]]*$q($forbidden)$q" \
    "the core names a crate that reaches the browser, the clock, randomness, or I/O"
fi
engine="$(awk -F'"' '/^\[package\]/ { p = 1; next } /^\[/ { p = 0 } p && /^name[[:space:]]*=/ { print $2; exit }' "$core" 2> /dev/null)"
if [[ -f Cargo.lock ]] && ! grep -qx "name = \"$engine\"" Cargo.lock; then
  problems+=("Cargo.lock: no package named \"${engine:-?}\", the core crate of $core; regenerate the lock")
elif [[ -f Cargo.lock ]]; then
  while IFS= read -r crate; do
    problems+=("Cargo.lock: the core depends on $crate through its dependencies")
  done < <(awk -v forbidden="^($forbidden)$" -v root="$engine" '
    /^\[\[package\]\]/ { name = ""; in_deps = 0; next }
    /^name = / { gsub(/"/, "", $3); name = $3; next }
    /^dependencies = \[/ { in_deps = 1; next }
    in_deps && /^\]/ { in_deps = 0; next }
    in_deps { dep = $0; gsub(/[",]/, "", dep); split(dep, parts, " "); deps[name] = deps[name] " " parts[1] }
    END {
      queue[1] = root; head = 1; tail = 1; seen[root] = 1
      while (head <= tail) {
        current = queue[head++]
        n = split(deps[current], list, " ")
        for (i = 1; i <= n; i++) if (!(list[i] in seen)) { seen[list[i]] = 1; queue[++tail] = list[i] }
      }
      for (crate in seen) if (crate ~ forbidden) print crate
    }' Cargo.lock | sort)
fi

# 2. Bridge
for dir in packages examples; do
  while IFS= read -r file; do
    [[ "$file" == packages/comb/src/bridge/* ]] && continue
    report "$file" "${specifier}${inside}*wasm/engine${inside}*${quote}" \
      "only packages/comb/src/bridge/ imports the WebAssembly package"
  done < <(sources "$dir")
done

# 3. Render
while IFS= read -r file; do
  report "$file" '\b(GraphState|GraphStore|getState|setState|subscribe)\b' \
    "the render layer sees GraphView only and never reaches the store"
done < <(sources packages/comb/src/render)

# 4. Examples
while IFS= read -r file; do
  report "$file" "${specifier}((comb|${inside}*/comb)/${inside}*|${inside}*packages/comb${inside}*)${quote}" \
    "an example imports only the package entries \"comb\", \"comb/testing\", and \"comb/engine.wasm\"" \
    "${specifier}comb/(testing|engine\.wasm(\?url)?)${quote}"
done < <(sources examples)
# No example imports another: a relative specifier that resolves into the directory of another
# example, or the package name of another example's workspace, bare or with a path below it.
names=()
for manifest in examples/*/package.json; do
  [[ -f "$manifest" ]] || continue
  name="$(sed -nE 's/^[[:space:]]*"name"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/p' "$manifest" | head -n 1)"
  if [[ -n "$name" ]]; then
    names+=("${manifest%/package.json}|$name")
  else
    problems+=("$manifest: no \"name\" the check can read, to find the example's imports by")
  fi
done
while IFS= read -r file; do
  own="${file#examples/}"
  own="examples/${own%%/*}"
  while IFS=: read -r line target; do
    target="$(realpath -m --relative-to=. "$(dirname "$file")/$target")"
    # The directory under examples/ the path lies in, or names itself.
    other="${target#examples/}"
    other="examples/${other%%/*}"
    if [[ "$target" == examples/* && -d "$other" && "$other" != "$own" ]]; then
      problems+=("$file:$line: no example imports another, here $other")
    fi
  done < <(grep -noE "${specifier}\.\.?/${inside}*${quote}" "$file" \
    | sed -E "s/^([0-9]+):.*${quote}(${inside}*)${quote}\$/\1:\2/")
  for entry in "${names[@]}"; do
    [[ "${entry%%|*}" == "$own" ]] && continue
    # A package name holds lower-case letters, digits, and "-._~@/"; of these only "." is special.
    escaped="${entry#*|}"
    escaped="${escaped//./\\.}"
    report "$file" "${specifier}${escaped}(/${inside}*)?${quote}" \
      "no example imports another, here ${entry%%|*}"
  done
done < <(sources examples)

# 5. Drawing
while IFS= read -r file; do
  report "$file" '\b(Text|HTMLText|SplitText)\b' \
    "the render layer draws text as BitmapText, never as Text, HTMLText, or SplitText"
done < <(sources packages/comb/src/render)
edges="packages/comb/src/render/edges.ts"
if [[ -d packages/comb/src/render && ! -f "$edges" ]]; then
  problems+=("$edges: missing; the edges layer of the render layer lives there")
elif [[ -f "$edges" ]]; then
  report "$edges" '\bGraphics\b' "the edges layer draws its edges as one mesh, never by Graphics"
fi
fill="packages/comb/src/render/edges-canvas.ts"
if [[ -f "$fill" ]]; then
  s='[[:space:]]*'
  field="${s}readonly[[:space:]]+[A-Za-z_][A-Za-z0-9_]*$s=${s}new Graphics[(][)];?$s"
  import="import[[:space:]][^;]*from$s$quote$inside*$quote;?$s"
  # Lines naming Graphics outside an import and the field, and imports that rename it; a
  # multi-line import runs from `import ... {` to the line with its closing brace.
  lines="$(awk -v field="^$field\$" -v import="^$import\$" -v closing="^[^;]*}${s}from$s$quote$inside*$quote;?$s\$" '
    { names = $0 ~ /(^|[^A-Za-z0-9_$])Graphics([^A-Za-z0-9_$]|$)/
      renamed = $0 ~ /(^|[^A-Za-z0-9_$])Graphics[[:space:]]+as([^A-Za-z0-9_$]|$)/ }
    block && /}/ { block = 0; if (renamed || (names && $0 !~ closing)) print FNR; next }
    block { if (renamed) print FNR; next }
    $0 ~ import { if (renamed) print FNR; next }
    /^import[[:space:]][^}]*\{[^}]*$/ { block = 1; if (renamed) print FNR; next }
    names && $0 !~ field { print FNR }' "$fill")" \
    || problems+=("$fill: the check could not read it")
  while IFS= read -r line; do
    [[ -n "$line" ]] \
      && problems+=("$fill:$line: the Canvas 2D fallback names Graphics only in imports and one field")
  done <<< "$lines"
  fields="$(grep -cE "^$field$" "$fill")"
  if [[ "$fields" != 1 ]]; then
    problems+=("$fill: the Canvas 2D fallback fills all edges into one Graphics field, found $fields")
  fi
fi

# 6. Boundaries
# The rows: <row> | <files> | <the modules they must not import> | <the names they may import of
# those modules, as a pattern, or ->. A set is a list of globs over module paths, each a source
# file's path without its extension; a glob with a leading '!' takes the paths it matches out,
# and '*' matches across '/'. Each glob of a row's files that takes no path out must match a
# source file. The rows and what decides each:
#   render           the scene draws from the store and the engine alone, and takes the viewport's
#                    arithmetic from the store; the check's own rule, no ADR decides it
#   gestures         no gesture imports another gesture's module, a gesture being any module of
#                    interaction/ that is no helper named here; the check's own rule, no ADR
#                    decides it
#   diagrams         no diagram of the UML example imports another diagram's module (G-12)
#   diagrams-shared  what the diagrams share imports no diagram's module (G-12)
#   generic          the generic modules import no diagram's or family's module (G-12)
#   main             main.ts imports a diagram's descriptor alone from a diagram's or a family's
#                    module (G-12)
interaction="packages/comb/src/interaction"
uml="examples/uml/src"
gestures="$interaction/* !$interaction/*.test"
for helper in index gesture guard drag regions delete; do gestures+=" !$interaction/$helper"; done
diagrams="$uml/*-diagram"
families="$uml/activity"
boundaries="render | packages/comb/src/render/* | $interaction $interaction/* | -
gestures | $gestures | $gestures | -
diagrams | $diagrams | $diagrams | -
diagrams-shared | $uml/shared $families | $diagrams | -
generic | $uml/diagram $uml/sidebar | $diagrams $families | -
main | $uml/main | $diagrams $families | [A-Z_]+_DIAGRAM"

# in_set <path> <set> — whether the module path is in the set.
in_set() {
  local glob found=1
  local -a globs
  read -r -a globs <<< "$2"
  for glob in "${globs[@]}"; do
    # shellcheck disable=SC2053 # the glob is a pattern
    if [[ "$glob" == '!'* ]]; then
      [[ "$1" == ${glob#!} ]] && return 1
    elif [[ "$1" == $glob ]]; then
      found=0
    fi
  done
  return "$found"
}

# imports <file> — each relative module specifier of the file, as '<line>\t<specifier>\t<names>':
# the line the specifier stands on, and the names a statement `import { … } from` or
# `export { … } from` takes, comma-separated, without `type` and an alias, or '*' for any other
# form: a namespace, a default, a side effect, `export *`, a dynamic import, or a require. It reads
# the specifier as rules 2 and 4 do, and across lines: a comment may stand before it, and the
# keyword and the specifier may stand on different lines. The names are read with the comments of
# the statement left out.
imports() {
  awk '
    { text = text $0 "\n" }
    END {
      q = "[\"'"'"'`]"; s = "[ \t\n]*"
      spec = "(^|[^A-Za-z0-9_$.])(from|import|require)" s "\\(?" s "(/\\*([^*]|\\*[^/])*\\*/" s ")?" \
        q "\\.\\.?/[^\"'"'"'`]*" q
      rest = text; done = 0
      while (match(rest, spec)) {
        start = RSTART; size = RLENGTH; hit = substr(rest, start, size)
        # The keyword, and the quote after it; what stands before the keyword is the text before.
        match(hit, /(from|import|require)/); k = RSTART; keyword = substr(hit, k, RLENGTH)
        before = substr(text, 1, done + start - 1 + k - 1)
        done += start + size - 1
        rest = substr(rest, start + size)
        after = substr(hit, k + length(keyword))
        match(after, q); p = k + length(keyword) + RSTART - 1
        path = substr(hit, p + 1, length(hit) - p - 1)
        gsub(/[\t\n]/, " ", path)
        upto = before substr(hit, k, p - k + 1)
        line = gsub(/\n/, "", upto) + 1
        names = "*"
        if (keyword == "from") {
          # The statement the from ends, its comments left out: from its import or export on.
          # One scan from the left: whichever of // and /* comes first opens the comment; a //
          # comment ends at its newline, a /* comment at the next */.
          code = ""; t = before
          while (match(t, /\/[\/*]/)) {
            code = code substr(t, 1, RSTART - 1) " "
            opener = substr(t, RSTART + 1, 1); t = substr(t, RSTART + 2)
            if (opener == "/") { e = index(t, "\n"); t = e ? substr(t, e) : "" }
            else { e = index(t, "*/"); t = e ? substr(t, e + 2) : "" }
          }
          code = code t
          t = code; at = 0; last = 0
          while (match(t, /(^|[^A-Za-z0-9_$.])(import|export)[^A-Za-z0-9_$]/)) {
            at += RSTART + RLENGTH - 1; last = at
            t = substr(t, RSTART + RLENGTH)
          }
          clause = substr(code, last)
          gsub(/[ \t\n]+/, " ", clause)
          sub(/^ /, "", clause); sub(/^type /, "", clause); sub(/ $/, "", clause)
          if (last && clause ~ /^\{[^{}]*\}$/) {
            n = split(substr(clause, 2, length(clause) - 2), parts, ",")
            names = ""
            for (i = 1; i <= n; i++) {
              name = parts[i]
              gsub(/^ | $/, "", name)
              sub(/^type /, "", name)
              sub(/ as .*$/, "", name)
              if (name != "") names = names (names == "" ? "" : ",") name
            }
            if (names == "") names = "*"
          }
        }
        printf "%d\t%s\t%s\n", line, path, names
      }
    }' "$1"
}

mapfile -t modules < <(sources packages; sources examples)
while IFS=$'\x1f' read -r row files targets admitted; do
  read -r -a globs <<< "$files"
  for glob in "${globs[@]}"; do
    [[ "$glob" == '!'* ]] && continue
    matched=""
    for file in "${modules[@]}"; do
      # shellcheck disable=SC2053 # the glob is a pattern
      [[ "${file%.*}" == $glob ]] && in_set "${file%.*}" "$files" && { matched=1; break; }
    done
    [[ -n "$matched" ]] \
      || problems+=("boundary $row: no source file matches $glob [structure/boundary:unread]")
  done
  for file in "${modules[@]}"; do
    in_set "${file%.*}" "$files" || continue
    while IFS=$'\t' read -r line specifier names; do
      specifier="${specifier%%\?*}"
      resolved="$(realpath -m --relative-to=. "$(dirname "$file")/$specifier")"
      target="$resolved"
      [[ "$target" =~ ^(.+)\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$ ]] && target="${BASH_REMATCH[1]}"
      if [[ "$target" == "${file%.*}" ]] || ! in_set "$target" "$targets"; then continue; fi
      if [[ "$admitted" != - && "$names" != '*' ]]; then
        IFS=, read -r -a taken <<< "$names"
        other=""
        for name in "${taken[@]}"; do [[ "$name" =~ ^($admitted)$ ]] || other=1; done
        [[ -n "$other" ]] || continue
      fi
      # The file the specifier names, where the tree holds it.
      shown="$target"
      for candidate in "$resolved" "$target".{ts,tsx,mts,cts,js,jsx,mjs,cjs} \
        "$target"/index.{ts,tsx,mts,cts,js,jsx,mjs,cjs}; do
        [[ -f "$candidate" ]] && { shown="$candidate"; break; }
      done
      but=""
      [[ "$admitted" == - ]] || but=" except names matching $admitted"
      problems+=("$file:$line: imports $shown, which the boundary $row forbids$but [structure/boundary:imports]")
    done < <(imports "$file")
  done
done <<< "${boundaries// | /$'\x1f'}"

if ((${#problems[@]})); then
  echo "Structure check FAILED (ARCH-one-workspace-per-example, REN-virtualized-nested-scene, REN-webgl2-or-canvas-fallback, G-12, and the check's own rules):" >&2
  printf '  - %s\n' "${problems[@]}" >&2
  exit 1
fi
echo "Structure check passed (core, bridge, render, examples, drawing, boundaries)."
