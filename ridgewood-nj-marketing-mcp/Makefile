all:	up test down

logs:
	docker compose logs
	
up:
	docker compose up -d

down:
	docker compose down

test:	curl-test mcp-test mcp-client-test

cargo-check:
	docker compose run --rm ridgewood_marketing_api cargo check 1> ridgewood_marketing_api-cargo-check.1 2> ridgewood_marketing_api-cargo-check.2
	docker compose run --rm ridgewood_web_api cargo check 1> ridgewood_web_api-cargo-check.1 2> ridgewood_web_api-cargo-check.2
	docker compose run --rm ridgewood_e2e_test cargo check 1> ridgewood_e2e_test-cargo-check.1 2> ridgewood_e2e_test-cargo-check.2
	docker compose run --rm ridgewood_mcp_client cargo check 1> ridgewood_mcp_client-cargo-check.1 2> ridgewood_mcp_client-cargo-check.2

cargo-build:
	docker compose run --rm ridgewood_marketing_api cargo build 1> ridgewood_marketing_api-cargo-build.1 2> ridgewood_marketing_api-cargo-build.2
	docker compose run --rm ridgewood_web_api cargo build 1> ridgewood_web_api-cargo-build.1 2> ridgewood_web_api-cargo-build.2
	docker compose run --rm ridgewood_e2e_test cargo build 1> ridgewood_e2e_test-cargo-build.1 2> ridgewood_e2e_test-cargo-build.2
	docker compose run --rm ridgewood_mcp_client cargo build 1> ridgewood_mcp_client-cargo-build.1 2> ridgewood_mcp_client-cargo-build.2

cargo-test:
	docker compose run --rm ridgewood_marketing_api cargo test -- --no-capture 1> ridgewood_marketing_api-cargo-test.1 2> ridgewood_marketing_api-cargo-test.2
	docker compose run --rm ridgewood_web_api cargo test -- --no-capture 1> ridgewood_web_api-cargo-test.1 2> ridgewood_web_api-cargo-test.2
	docker compose run --rm ridgewood_e2e_test cargo test -- --no-capture 1> ridgewood_e2e_test-cargo-test.1 2> ridgewood_e2e_test-cargo-test.2
	docker compose run --rm ridgewood_mcp_client cargo test -- --no-capture 1> ridgewood_mcp_client-cargo-test.1 2> ridgewood_mcp_client-cargo-test.2

curl-test: 
	curl -s http://localhost:3000/towns/ridgewood | jq .

mcp-test: mcp-test-base mcp-test-sse mcp-test-errors

mcp-test-base:
	curl -s http://localhost:3000/mcp/tools | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "test-client", "version": "1.0.0"}}}' | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "get_influencers", "arguments": {"town_name": "Ridgewood"}}}' | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "get_marketing_strategy", "arguments": {"town_name": "Ridgewood"}}}' | jq .

mcp-test-sse:
	@echo "Testing SSE keep-alive (should return \"keep_alive\"):"
	timeout 5s curl -N -s http://localhost:3000/mcp/sse | head -n 1 | sed 's/^data: //' | jq .

mcp-test-errors:
	@echo "Testing Error: Non-existent tool:"
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "non_existent_tool", "arguments": {"town_name": "Ridgewood"}}}' 
	@echo "Testing Error: Missing parameters:"
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "get_influencers"}}' 

mcp-client-test:
	docker compose run --rm ridgewood_mcp_client cargo run 1> mcp-client-test.1 2> mcp-client-test.2

ridgewood_marketing_api_dev:
	docker compose run --rm ridgewood_marketing_api bash

ridgewood_web_api_dev:
	docker compose run --rm ridgewood_web_api bash

ridgewood_e2e_test_dev:
	docker compose run --rm ridgewood_e2e_test bash

build:
	docker compose build

rust-sdk:;git clone https://github.com/modelcontextprotocol/rust-sdk.git
