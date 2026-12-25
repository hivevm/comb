# shellcheck shell=bash
#
# The scripts a listed script runs in turn (OPS-measuring-workflows-named-not-gates §3), read by the
# rule docs/check-lists of scripts/check-docs.sh and the rule github/check-lists of
# scripts/host/github/check-github.sh. Sourced, never run; it reads $ROOT and calls _contains of
# scripts/lib/check.sh, which the caller sources.

# with_nested <array name> — add to the named array, to any depth, every script under scripts/
# that a script in it runs by a line 'bash scripts/<name>.sh' or 'bash "$ROOT/scripts/<name>.sh"'.
# shellcheck disable=SC2016  # '$ROOT' in the pattern is the text sought, not an expansion
with_nested() {
  local -n _list="$1"
  local i=0 found
  while ((i < ${#_list[@]})); do
    if [[ -f "$ROOT/${_list[$i]}" ]]; then
      while IFS= read -r found; do
        _contains "$found" "${_list[@]}" || _list+=("$found")
      done < <(sed -n 's/^[[:space:]]*bash[[:space:]]\{1,\}"\{0,1\}\(\$ROOT\/\)\{0,1\}\(scripts\/[A-Za-z0-9._-]*\.sh\).*/\2/p' \
        "$ROOT/${_list[$i]}")
    fi
    i=$((i + 1))
  done
}
