#!/bin/bash
# benchmark.sh - Run full benchmark suite

RESULTS_DIR="./results"
BIN_DIR="./target/release"
mkdir -p $RESULTS_DIR

# Parameters to test
NUM_MESSAGES=50000
PAYLOAD_SIZES=(10 100 1000)
CONCURRENCY_LEVELS=(1 10 100)

# Clean old results
rm -f $RESULTS_DIR/*.csv

# For each payload size, we need to restart the gnmi_server with the correct -p
for p in "${PAYLOAD_SIZES[@]}"; do
  echo "=== Payload size: $p updates ==="

  # Start gNMI server with this payload size
  $BIN_DIR/gnmi_server -a 0.0.0.0:50051 -p $p &
  GNMI_PID=$!
  sleep 1

  for c in "${CONCURRENCY_LEVELS[@]}"; do
    echo "  gNMI: p=$p, c=$c, n=$NUM_MESSAGES"
    $BIN_DIR/gnmi_client \
      -a 127.0.0.1:50051 \
      -n $NUM_MESSAGES -p $p -c $c \
      -o "$RESULTS_DIR/gnmi_p${p}_c${c}.csv"
  done

  kill $GNMI_PID 2>/dev/null
  wait $GNMI_PID 2>/dev/null
  sleep 1

  # Start TAAS server
  $BIN_DIR/taas_server -a 0.0.0.0:50052 &
  TAAS_PID=$!
  sleep 1

  for c in "${CONCURRENCY_LEVELS[@]}"; do
    echo "  TAAS: p=$p, c=$c, n=$NUM_MESSAGES"
    $BIN_DIR/taas_client \
      -a 127.0.0.1:50052 \
      -n $NUM_MESSAGES -p $p -c $c \
      -o "$RESULTS_DIR/taas_p${p}_c${c}.csv"
  done

  kill $TAAS_PID 2>/dev/null
  wait $TAAS_PID 2>/dev/null
  sleep 1
done

# Combine results
head -1 $(ls $RESULTS_DIR/gnmi_*.csv | head -1) > $RESULTS_DIR/combined.csv
tail -n +2 -q $RESULTS_DIR/gnmi_*.csv $RESULTS_DIR/taas_*.csv >> $RESULTS_DIR/combined.csv

echo "Results saved to $RESULTS_DIR/combined.csv"
