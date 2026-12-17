# ARA 1033 — Biodiversity Guardian
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1033 demo

serve: build
	./bin/ara1033 serve

grafico: build
	./bin/ara1033 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara1033 demo > /dev/null
	./bin/ara1033 proteger exemplo/reserva.json > /dev/null
	./bin/ara1033 proteger exemplo/reserva.json --lang pt > /dev/null
	./bin/ara1033 proteger exemplo/reserva.json --lang es > /dev/null
	./bin/ara1033 grafico /tmp/grafico-1033.svg
	diff assets/grafico.svg /tmp/grafico-1033.svg

clean:
	cargo clean
