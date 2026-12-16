# ARA 835 — Mapas Ilustrados
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara835 demo

serve: build
	./bin/ara835 serve

grafico: build
	./bin/ara835 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara835 grafico /tmp/grafico-835.svg
	diff assets/grafico.svg /tmp/grafico-835.svg
	./bin/ara835 demo > /dev/null
	./bin/ara835 mapa exemplo/mapa-demo.json /tmp/mapa-835.svg

clean:
	cargo clean
