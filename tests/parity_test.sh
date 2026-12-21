#!/usr/bin/env bash
set -euo pipefail

SYNA="${1:-./target/release/syna}"
TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

echo "=== Syna Cross-Language Execution & Complex Rust Compile Parity Test ==="

# 1. Complex Python source
cat > "$TMPDIR/sample.py" <<'EOF'
import math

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

# Array push, pop, and for-each
nums = [10, 20, 30]
nums.append(40)
last = nums.pop()
print("pop", last, "first", nums[0], "last", nums[len(nums) - 1])

s = 0
for v in nums:
    s += v
print("sum", s)

# Countdown loop with negative step
cd = 0
for k in range(5, 0, -1):
    cd += k
print("cd", cd)

# Math & string checks
name = "Syna"
print(name.upper(), name.lower())
if "yn" in name:
    print("found", "yes")
print("math", abs(-7), min(3, 9), max(3, 9), math.floor(math.sqrt(9 + 16)))

# String append & HashMap
msg = "hi"
msg += "!"
print(msg)

scores = {"a": 10, "b": 20}
scores["c"] = 30
print("score", scores["a"] + scores["b"] + scores["c"])
EOF

# 2. Complex Lua source
cat > "$TMPDIR/sample.lua" <<'EOF'
--[[ Clamp helper ]]
local function clamp(x, lo, hi)
    if x < lo then
        return lo
    elseif x > hi then
        return hi
    else
        return x
    end
end

local arr = {10, 20, 30, 40} -- 1-based array
local total = 0
for i = 1, #arr do
    total = total + clamp(arr[i], 15, 35)
end
print("clamped", total)
EOF

# 3. Complex Luai source
cat > "$TMPDIR/sample.luai" <<'EOF'
--[[ Fungsi pembatas nilai ]]
lokal fungsi batas(x, lo, hi)
    jika x < lo maka
        kembalikan lo
    atau_jika x > hi maka
        kembalikan hi
    selain_itu
        kembalikan x
    selesai
selesai

lokal arr = {10, 20, 30, 40} -- array 1-based
lokal total = 0
untuk i = 1, #arr lakukan
    total = total + batas(arr[i], 15, 35)
selesai
cetak("clamped", total)
EOF

# 4. Complex Fasthon source
cat > "$TMPDIR/sample.fsn" <<'EOF'
# Hitung jumlah kuadrat dengan Fasthon
fn square(x)
    return x * x
end

total = 0
for i = 1 to 5 do
    total += square(i)
end
print("sq_sum", total)
EOF

# 5. Complex JavaScript source
cat > "$TMPDIR/sample.js" <<'EOF'
/* Filter even numbers */
function isEven(n) {
    return n % 2 === 0;
}

let list = [3, 6, 9, 12]; // numbers
let evens = 0;
for (const v of list) {
    if (!isEven(v)) {
        continue;
    }
    evens += v;
}
console.log("evens", evens);
EOF

# 6. Complex Rust source
cat > "$TMPDIR/sample.rs" <<'EOF'
/* Square helper */
fn square(x: i64) -> i64 {
    return x * x;
}

fn main() {
    // Sum of squares
    let mut total = 0; // accumulator
    for i in 1..=5 {
        total += square(i);
    }
    println!("{} {}", "sq_sum", total);
}
EOF

run_suite() {
    local src="$1"
    local from="$2"
    local expected="$3"
    local comment_marker="$4"

    for target in lua python js rust; do
        case "$target" in
            lua) ext="lua" ;;
            python) ext="py" ;;
            js) ext="js" ;;
            rust) ext="rs" ;;
        esac
        out="$TMPDIR/${from}_to_${target}.${ext}"
        "$SYNA" "$src" -f "$from" -t "$target" -o "$out"

        grep -q "$comment_marker" "$out" || {
            echo "FAIL: missing comment '$comment_marker' in $from -> $target"
            cat "$out"
            exit 1
        }

        case "$target" in
            lua) actual="$(lua5.4 "$out")" ;;
            python) actual="$(python3 "$out")" ;;
            js) actual="$(node "$out")" ;;
            rust)
                rustc "$out" -o "$TMPDIR/bin_${from}_to_rs"
                actual="$("$TMPDIR/bin_${from}_to_rs")"
                ;;
        esac

        if [ "$actual" != "$expected" ]; then
            echo "FAIL: $from -> $target output mismatch!"
            echo "--- expected ---"
            echo "$expected"
            echo "--- actual ---"
            echo "$actual"
            echo "--- generated code ---"
            cat "$out"
            exit 1
        fi
        echo "PASS: $from -> $target"
    done
}

EXP_PY="$(python3 "$TMPDIR/sample.py")"
EXP_LUA="$(printf "clamped 100")"
EXP_JS="$(node "$TMPDIR/sample.js")"
EXP_RS="$(printf "sq_sum 55")"

run_suite "$TMPDIR/sample.py" python "$EXP_PY" "Calculate factorial recursively"
run_suite "$TMPDIR/sample.lua" lua "$EXP_LUA" "Clamp helper"
run_suite "$TMPDIR/sample.luai" luai "$EXP_LUA" "Fungsi pembatas nilai"
run_suite "$TMPDIR/sample.fsn" fasthon "$EXP_RS" "Hitung jumlah kuadrat"
run_suite "$TMPDIR/sample.js" js "$EXP_JS" "Filter even numbers"
run_suite "$TMPDIR/sample.rs" rust "$EXP_RS" "Square helper"

# 7. Whole-project folder conversion test
mkdir -p "$TMPDIR/proj_in/sub"
cp "$TMPDIR/sample.lua" "$TMPDIR/proj_in/clamp.lua"
cp "$TMPDIR/sample.luai" "$TMPDIR/proj_in/sub/batas.luai"
cp "$TMPDIR/sample.fsn" "$TMPDIR/proj_in/sq.fsn"
echo "# Asset" > "$TMPDIR/proj_in/README.md"

"$SYNA" "$TMPDIR/proj_in" -t rust -o "$TMPDIR/proj_out"
test -f "$TMPDIR/proj_out/clamp.rs"
test -f "$TMPDIR/proj_out/sub/batas.rs"
test -f "$TMPDIR/proj_out/sq.rs"
test -f "$TMPDIR/proj_out/README.md"
rustc "$TMPDIR/proj_out/clamp.rs" -o "$TMPDIR/proj_clamp_bin"
rustc "$TMPDIR/proj_out/sub/batas.rs" -o "$TMPDIR/proj_batas_bin"
rustc "$TMPDIR/proj_out/sq.rs" -o "$TMPDIR/proj_sq_bin"
echo "PASS: whole-project folder conversion -> rust compile"

echo "=== All 24 complex parity tests + folder conversion passed 100%! ==="
