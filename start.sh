#!/bin/bash

# Start all services for the Code Explainer

echo "🚀 Starting Code Explainer services..."

# Start Rust service in background
echo "Starting Rust AST service on port 3001..."
cd rust
cargo run &
RUST_PID=$!
cd ..

# Wait a bit for Rust service to start
sleep 3

# Start Python service in background
echo "Starting Python prompt service on port 3002..."
cd python
python main.py &
PYTHON_PID=$!
cd ..

# Wait a bit for Python service to start
sleep 3

# Start web UI
echo "Starting web UI on port 3000..."
cd web
npm run dev &
WEB_PID=$!
cd ..

echo ""
echo "✅ All services started!"
echo "   - Rust AST service: http://localhost:3001"
echo "   - Python service: http://localhost:3002"
echo "   - Web UI: http://localhost:3000"
echo ""
echo "Press Ctrl+C to stop all services"

# Wait for user interrupt
trap "kill $RUST_PID $PYTHON_PID $WEB_PID 2>/dev/null; exit" INT
wait
