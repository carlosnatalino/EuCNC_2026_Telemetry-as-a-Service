#!/bin/bash
# scale.sh - Independent scaling validation experiment.
# Varies number of injectors (servers) and collectors (clients) independently.
# Measures aggregate throughput for each configuration.

set -e
BIN_DIR="./target/release"
OUT_DIR="./results/scaling"
mkdir -p "$OUT_DIR"

PAYLOAD=100
CONCURRENCY=10
N_PER_CLIENT=20000
BASE_PORT=60050

start_injectors() {
  local count=$1
  PIDS=()
  for ((i=0; i<count; i++)); do
    port=$((BASE_PORT + i))
    "$BIN_DIR/taas_server" -a "0.0.0.0:$port" > /dev/null 2>&1 &
    PIDS+=($!)
  done
  sleep 1
}

stop_injectors() {
  for pid in "${PIDS[@]}"; do
    kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
  sleep 1
}

run_config() {
  local n_coll=$1
  local n_inj=$2
  local tag="c${n_coll}_i${n_inj}"
  echo "=== collectors=$n_coll injectors=$n_inj ==="
  start_injectors "$n_inj"

  local start_ns
  start_ns=$(date +%s%N)
  CLIENT_PIDS=()
  for ((k=0; k<n_coll; k++)); do
    port=$((BASE_PORT + (k % n_inj)))
    csv="$OUT_DIR/${tag}_coll${k}.csv"
    "$BIN_DIR/taas_client" \
      -a "127.0.0.1:$port" \
      -n "$N_PER_CLIENT" \
      -p "$PAYLOAD" \
      -c "$CONCURRENCY" \
      --source-id "coll-${k}" \
      -o "$csv" > /dev/null 2>&1 &
    CLIENT_PIDS+=($!)
  done

  for pid in "${CLIENT_PIDS[@]}"; do
    wait "$pid"
  done
  local end_ns
  end_ns=$(date +%s%N)

  local elapsed_s
  elapsed_s=$(awk "BEGIN {printf \"%.6f\", ($end_ns - $start_ns)/1e9}")
  local total_msgs=$((n_coll * N_PER_CLIENT))
  local agg_mps
  agg_mps=$(awk "BEGIN {printf \"%.2f\", $total_msgs / $elapsed_s}")
  echo "$n_coll,$n_inj,$total_msgs,$elapsed_s,$agg_mps" >> "$OUT_DIR/summary.csv"
  echo "  elapsed=${elapsed_s}s total=${total_msgs} agg=${agg_mps} msg/s"

  stop_injectors
}

echo "collectors,injectors,total_msgs,elapsed_s,aggregate_msg_per_s" > "$OUT_DIR/summary.csv"

# Scenario A: fix injectors=1, vary collectors
for n_coll in 1 2 4 8; do
  run_config "$n_coll" 1
done

# Scenario B: match 1:1, scale both
for n in 2 4 8; do
  run_config "$n" "$n"
done

# Scenario C: fix collectors=8, vary injectors
for n_inj in 2 4 8; do
  run_config 8 "$n_inj"
done

echo "=== summary ==="
cat "$OUT_DIR/summary.csv"
