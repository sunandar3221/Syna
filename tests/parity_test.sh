#!/usr/bin/env bash
set -euo pipefail

SYNA="${1:-./target/release/syna}"
TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

echo "=== Syna Cross-Language Execution Parity Test ==="

cat > "$TMPDIR/sample.py" <<'EOF'
# Calculate factorial recursively
def factorial(n):
    if n <= 1:
        return 1
    return n * factorial(n - 1)

# Accumulate values with a loop
total = 0 # running sum
for i in range(1, 6):
    if i == 3:
        continue
    total += factorial(i)

print("total", total)

nums = [10, 20, 30]
print("first", nums[0], "last", nums[2])
EOF

EXPECTED="$(python3 "$TMPDIR/sample.py")"
echo "Expected output:"
echo "$EXPECTED"

for target in lua python js rust; do
    case "$target" in
        lua) ext="lua" ;;
        python) ext="py" ;;
        js) ext="js" ;;
        rust) ext="rs" ;;
    esac
    out="$TMPDIR/out.$ext"
    "$SYNA" "$TMPDIR/sample.py" -t "$target" -o "$out"

    # Verify comment preservation
    grep -q "Calculate factorial recursively" "$out" || { echo "FAIL: missing comment in $target"; cat "$out"; exit 1; }
    grep -q "running sum" "$out" || { echo "FAIL: missing inline comment in $target"; cat "$out"; exit 1; }

    case "$target" in
        lua) actual="$(lua5.4 "$out")" ;;
        python) actual="$(python3 "$out")" ;;
        js) actual="$(node "$out")" ;;
        rust)
            rustc "$out" -o "$TMPDIR/out_rs"
            actual="$("$TMPDIR/out_rs")"
            ;;
    esac

    if [ "$actual" != "$EXPECTED" ]; then
        echo "FAIL: python -> $target output mismatch!"
        echo "--- expected ---"
        echo "$EXPECTED"
        echo "--- actual ---"
        echo "$actual"
        echo "--- generated code ---"
        cat "$out"
        exit 1
    fi
    echo "PASS: python -> $target"
done

echo "=== All parity tests passed 100%! ==="
