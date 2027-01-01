#!/usr/bin/env bash
# Gate for the 6 beta.0 React fixtures: every assertion below is copied from
# tests/fixtures/spec/F{1..6}-*.md §4 (A-criteria), plus anchor+1 (00-overview §6).
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="${BIN:-$HERE/target/x86_64-unknown-linux-musl/release/xfast}"
[ -x "$BIN" ] || BIN="$HERE/bin/xfast"
FIX="$HERE/fixtures"
TMP="$(mktemp -d)"
PASS=0
FAIL=0

ok()   { PASS=$((PASS+1)); printf '  PASS  %s\n' "$1"; }
bad()  { FAIL=$((FAIL+1)); printf '  FAIL  %s\n' "$1"; }
check(){ if eval "$2" >/dev/null 2>&1; then ok "$1"; else bad "$1"; fi; }

# assert <label> <case> <jq-filter>   (filter must exit non-zero / false on failure)
assertj() { check "$1" "jq -e '$3' '$TMP/$2.json'"; }

# anchor+1: expected line == 1 + (line of `xfast-expect...: <rule>` in source)
assertline() {
  local case=$1 file=$2 rule=$3 jqsel=$4 want got
  want=$(grep -n "xfast-expect.*: *$rule\$" "$FIX/$case/input/$file" | head -1 | cut -d: -f1)
  got=$(jq -r "$jqsel" "$TMP/$case.json")
  check "anchor+1 $case $file ($rule) exp=$((want+1)) got=$got" "[ \"$got\" = \"$((want+1))\" ]"
}

for c in react-mini react-async-waterfall react-bundle react-rerender react-guards react-clean; do
  "$BIN" analyze "$FIX/$c" --deterministic --format json > "$TMP/$c.json" || { bad "$c: analyze exited non-zero"; continue; }
  "$BIN" analyze "$FIX/$c" --deterministic --format json > "$TMP/$c.2.json"
  "$BIN" analyze "$FIX/$c" --deterministic --format yaml > "$TMP/$c.yaml"
done

echo "== cross-fixture =="
for c in react-mini react-async-waterfall react-bundle react-rerender react-guards react-clean; do
  check "$c deterministic (2 runs byte-identical)" "cmp -s '$TMP/$c.json' '$TMP/$c.2.json'"
  check "$c golden drift (expected.yaml, F*-A1)" "cmp -s '$TMP/$c.yaml' '$FIX/$c/expected.yaml'"
  check "$c stdout key order (yaml-v1 §4.5)" \
    "[ \"\$(jq -r 'keys_unsorted|join(\",\")' '$TMP/$c.json')\" = 'schema_version,tool,run,environment,capabilities,findings,budgets,metrics,verdict,summary,suppressed' ]"
  check "$c run.id sha256 shape" "jq -e '.run.id|test(\"^sha256:[0-9a-f]{64}\$\")' '$TMP/$c.json'"
  check "$c run.offline true" "jq -e '.run.offline == true' '$TMP/$c.json'"
  check "$c capabilities full/degraded" "jq -e '.capabilities.analysis==\"full\" and .capabilities.measurement==\"degraded\"' '$TMP/$c.json'"
  check "$c every finding has non-empty decision_path" "jq -e '[.findings[]|.decision_path|length>=1]|all' '$TMP/$c.json'"
  check "$c findings sorted by (file,line,rule)" \
    "jq -e '[.findings[]|[.location.file,.location.line,.rule]] as \$a | \$a == (\$a|sort)' '$TMP/$c.json'"
  check "$c severity in enum" "jq -e '[.findings[].severity]|all(.==\"critical\" or .==\"high\" or .==\"medium\" or .==\"low\")' '$TMP/$c.json'"
  check "$c budgets empty (beta.0)" "jq -e '.budgets == []' '$TMP/$c.json'"
done

echo "== F1 react-mini =="
assertj "findings==3, suppressed==0" react-mini '(.findings|length)==3 and (.suppressed|length)==0'
assertj "rule order" react-mini '[.findings[].rule]==["react.async.parallel","react.async.cheap_condition_before_await","react.async.defer_await"]'
assertj "all confidence 1.0" react-mini '[.findings[].confidence]|all(.==1.0)'
assertj "R1 patch safe+template" react-mini '[.findings[]|select(.rule=="react.async.parallel")][0]|.patch.safe==true and .patch.template=="ts.await.join_to_promise_all"'
assertj "R2 patch safe" react-mini '[.findings[]|select(.rule=="react.async.cheap_condition_before_await")][0].patch.safe==true'
assertj "R3 patch unsafe" react-mini '[.findings[]|select(.rule=="react.async.defer_await")][0]|.patch!=null and .patch.safe==false'
assertj "impact_source verbatim" react-mini '[.findings[].impact_source]|index("vercel-react-best-practices#async-parallel#CRITICAL")!=null'
assertj "target=input, stacks=[react]" react-mini '.run.target=="input" and .run.stacks==["react"]'
assertline react-mini app/dashboard/page.tsx react.async.parallel '[.findings[]|select(.rule=="react.async.parallel")][0].location.line'
assertline react-mini lib/flags.ts react.async.cheap_condition_before_await '[.findings[]|select(.rule=="react.async.cheap_condition_before_await")][0].location.line'
assertline react-mini lib/profile.ts react.async.defer_await '[.findings[]|select(.rule=="react.async.defer_await")][0].location.line'

echo "== F2 react-async-waterfall =="
assertj "findings==3, suppressed==0" react-async-waterfall '(.findings|length)==3 and (.suppressed|length)==0'
assertj "rule order" react-async-waterfall '[.findings[].rule]==["react.async.dependencies","react.async.api_routes","react.async.suspense_boundaries"]'
assertj "all confidence 1.0" react-async-waterfall '[.findings[].confidence]|all(.==1.0)'
assertj "R4 null patch + file" react-async-waterfall '[.findings[]|select(.rule=="react.async.dependencies")][0]|.patch==null and .location.file=="app/api/profile/route.ts"'
assertj "R5 patch safe" react-async-waterfall '[.findings[]|select(.rule=="react.async.api_routes")][0].patch.safe==true'
assertj "R6 patch unsafe + file" react-async-waterfall '[.findings[]|select(.rule=="react.async.suspense_boundaries")][0]|.patch!=null and .patch.safe==false and .location.file=="app/product/[id]/page.tsx"'
assertline react-async-waterfall app/api/profile/route.ts react.async.dependencies '[.findings[]|select(.rule=="react.async.dependencies")][0].location.line'
assertline react-async-waterfall app/api/report/route.ts react.async.api_routes '[.findings[]|select(.rule=="react.async.api_routes")][0].location.line'
assertline "react-async-waterfall" "app/product/[id]/page.tsx" react.async.suspense_boundaries '[.findings[]|select(.rule=="react.async.suspense_boundaries")][0].location.line'

echo "== F3 react-bundle =="
assertj "findings==5, suppressed==0" react-bundle '(.findings|length)==5 and (.suppressed|length)==0'
assertj "rule order (R10 x2)" react-bundle '[.findings[].rule]==["react.bundle.analyzable_paths","react.bundle.barrel_imports","react.bundle.dynamic_imports","react.bundle.defer_third_party","react.bundle.analyzable_paths"]'
assertj "R7 patch unsafe + file" react-bundle '[.findings[]|select(.rule=="react.bundle.barrel_imports")][0]|.patch!=null and .patch.safe==false and .location.file=="app/editor/Editor.tsx"'
assertj "R8 advisory conf + null patch" react-bundle '[.findings[]|select(.rule=="react.bundle.dynamic_imports")][0]|.patch==null and (.confidence>=0.60 and .confidence<=0.95)'
assertj "R9 patch safe" react-bundle '[.findings[]|select(.rule=="react.bundle.defer_third_party")][0].patch.safe==true'
assertj "R10 both forms" react-bundle '[.findings[]|select(.rule=="react.bundle.analyzable_paths")|.location.file]|sort==["app/api/files/route.ts","lib/loadFrames.ts"]'
assertj "others confidence 1.0" react-bundle '[.findings[]|select(.rule!="react.bundle.dynamic_imports")|.confidence]|all(.==1.0)'
assertline react-bundle app/editor/Editor.tsx react.bundle.barrel_imports '[.findings[]|select(.rule=="react.bundle.barrel_imports")][0].location.line'
assertline react-bundle app/layout.tsx react.bundle.defer_third_party '[.findings[]|select(.rule=="react.bundle.defer_third_party")][0].location.line'
assertline react-bundle app/api/files/route.ts react.bundle.analyzable_paths '[.findings[]|select(.location.file=="app/api/files/route.ts")][0].location.line'
assertline react-bundle lib/loadFrames.ts react.bundle.analyzable_paths '[.findings[]|select(.location.file=="lib/loadFrames.ts")][0].location.line'

echo "== F4 react-rerender =="
assertj "findings==3, suppressed==1" react-rerender '(.findings|length)==3 and (.suppressed|length)==1'
assertj "rule order" react-rerender '[.findings[].rule]==["react.rerender.simple_expression_in_memo","react.rerender.simple_expression_in_memo","react.rerender.memo"]'
assertj "R12 x2 safe+1.0" react-rerender '[.findings[]|select(.rule=="react.rerender.simple_expression_in_memo")]|length==2 and ([.[].patch.safe]|all) and ([.[].confidence]|all(.==1.0))'
assertj "R11 advisory" react-rerender '[.findings[]|select(.rule=="react.rerender.memo")][0]|.patch==null and (.confidence>=0.60 and .confidence<=0.95)'
assertj "suppressed verbatim" react-rerender '.suppressed[0]|.rule=="react.rerender.memo" and .reason=="conflict_with_react.rerender.simple_expression_in_memo" and .overruled_by=="react.rerender.simple_expression_in_memo" and .location.file=="components/MemoPanel.tsx"'
assertj "MemoPanel only R12" react-rerender '[.findings[]|select(.location.file=="components/MemoPanel.tsx")|.rule]==["react.rerender.simple_expression_in_memo"]'
assertline react-rerender components/Header.tsx react.rerender.simple_expression_in_memo '[.findings[]|select(.location.file=="components/Header.tsx")][0].location.line'
assertline react-rerender components/MemoPanel.tsx react.rerender.simple_expression_in_memo '[.findings[]|select(.location.file=="components/MemoPanel.tsx")][0].location.line'
assertline react-rerender components/ReportTable.tsx react.rerender.memo '[.findings[]|select(.rule=="react.rerender.memo")][0].location.line'

echo "== F5 react-guards =="
assertj "findings []" react-guards '.findings==[]'
assertj "suppressed []" react-guards '.suppressed==[]'
assertj "summary zero + {}" react-guards '.summary.findings==0 and .summary.by_severity=={}'
assertj "verdict empty" react-guards '.verdict.keep==[] and .verdict.revert==[]'
assertj "budgets [] metrics {}" react-guards '.budgets==[] and .metrics=={}'
check "exit 0 at --fail-on critical" "'$BIN' analyze '$FIX/react-guards' --fail-on critical >/dev/null"

echo "== F6 react-clean =="
assertj "findings [] suppressed []" react-clean '.findings==[] and .suppressed==[]'
assertj "summary exact" react-clean '.summary=={"findings":0,"by_severity":{},"estimated_total_gain":"none"}'
assertj "tool metadata" react-clean '.tool.name=="xfast" and (.tool.version|startswith("0.8.0-alpha")) and .tool.corpus=="performance-experts@1.0.3"'
assertj "run offline + stacks" react-clean '.run.offline==true and .run.stacks==["react"]'
assertj "capabilities analysis full" react-clean '.capabilities.analysis=="full"'
check "exit 0 default" "'$BIN' analyze '$FIX/react-clean' >/dev/null"
check "exit 1 at --fail-on medium (F1 has high findings)" "[ \"\$(set +e; '$BIN' analyze '$FIX/react-mini' --fail-on high >/dev/null; echo \$?)\" = 1 ]"

echo
echo "TOTAL: PASS=$PASS FAIL=$FAIL"
rm -rf "$TMP"
[ "$FAIL" -eq 0 ]
