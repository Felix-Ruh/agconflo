# The code markers of a Rust file that stand above or inside the items `names` lists, or where `lines` lists numbers
# of lines nearest above or on one of them: awk -v names="a b" -v lines="3 40" -f markers.awk FILE

BEGIN {
  count = split(names, listed, " ")
  for (at = 1; at <= count; at++) wanted[listed[at]] = 1
  changed = split(lines, line, " ")
}
/^[ \t]*\/\/ @.*,(IMPL|TRACE)_[A-Z0-9_]+,(impl|trace),/ {
  held = held $0 "\n"
  match($0, /[^ \t]/)
  # A marker no deeper than the item is the next one's.
  if (RSTART <= deep) inside = 0
  if (inside) printf "%s\n", $0
  marks++
  mark[marks] = $0
  stands[marks] = NR
  next
}
match($0, /(^|[ \t(])(fn|struct|enum|trait|mod|const|static|type|macro_rules!)[ \t]+[A-Za-z_][A-Za-z0-9_]*/) {
  item = substr($0, RSTART, RLENGTH)
  sub(/^.*[ \t]/, "", item)
  inside = (item in wanted)
  match($0, /[^ \t]/)
  deep = RSTART
  if (inside) printf "%s", held
  held = ""
  next
}
/^[ \t]*$/ { held = "" }
END {
  for (at = 1; at <= changed; at++) {
    nearest = 0
    for (one = 1; one <= marks; one++) if (stands[one] <= line[at]) nearest = one
    if (nearest && !(nearest in told)) { told[nearest] = 1; print mark[nearest] }
  }
}
