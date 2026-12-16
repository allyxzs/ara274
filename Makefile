# ARA 274 — Diáspora Conectada
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara274 demo

serve: build
	./bin/ara274 serve

grafico: build
	./bin/ara274 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara274 grafico /tmp/grafico-274.svg
	diff assets/grafico.svg /tmp/grafico-274.svg
	./bin/ara274 demo > /dev/null
	./bin/ara274 vinculos exemplo/comunidade.json > /dev/null

clean:
	cargo clean
