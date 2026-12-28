#!/bin/sh
# Run the complete native suite in bounded batches. Blood 0.0.19 reports
# cached verdicts separately, so require a fresh execution of each case.
set -eu
cd "$(dirname "$0")/.."
export BLOOD_NO_VERDICT_CACHE=1
mode=${1:-release}
case "$mode" in
    dev|release|asan) ;;
    *) echo "usage: $0 [dev|release|asan]" >&2; exit 2 ;;
esac
batch=${BEVY_TEST_BATCH_SIZE:-96}
case "$batch" in
    ''|*[!0-9]*|0*) echo "Invalid BEVY_TEST_BATCH_SIZE" >&2; exit 2 ;;
esac

suite() {
    if [ -n "${BEVY_BLOOD_DB:-}" ]; then
        blood test --db "$BEVY_BLOOD_DB" "$@"
    else
        blood test "$@"
    fi
}

mkdir -p .blood
logs=$(mktemp -d ".blood/tests-$mode.XXXXXXXX")
echo "Testing $mode. Logs in $logs"
suite --list > "$logs/list"
sed -n 's/ (depth 0, Direct) native$//p' "$logs/list" > "$logs/names"
total=$(awk 'END {print NR}' "$logs/names")
if [ "$total" -eq 0 ] || ! grep -qx "ok listed=$total picked=$total executed=0 passed=0 failed=0 skipped=0 refused=0" "$logs/list"; then
    echo "Incomplete test inventory. See $logs/list" >&2
    exit 1
fi
LC_ALL=C sort -u "$logs/names" > "$logs/unique"
if [ "$(awk 'END {print NR}' "$logs/unique")" -ne "$total" ]; then
    echo "Duplicate test names in $logs/names" >&2
    exit 1
fi

done_count=0
count=0
set --
while IFS= read -r name; do
    set -- "$@" -k "$name"
    count=$((count + 1))
    end=$((done_count + count))
    if [ "$count" -lt "$batch" ] && [ "$end" -lt "$total" ]; then continue; fi
    log="$logs/$end.log"
    echo "$mode $((done_count + 1))-$end of $total"
    if ! suite "--$mode" --engine native --exact --timeout 60 "$@" </dev/null > "$log" 2>&1 ||
       ! grep -qx "ok listed=0 picked=$count executed=$count passed=$count failed=0 skipped=0 refused=0" "$log"; then
        cat "$log" >&2
        echo "Failed $mode batch ending at $end. See $log" >&2
        exit 1
    fi
    done_count=$end
    count=0
    set --
done < "$logs/names"
test "$done_count" -eq "$total"
echo "$mode passed all $total tests"
