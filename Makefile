.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1455 demo
serve: build
	./bin/ara1455 serve
grafico: build
	./bin/ara1455 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1455 grafico /tmp/ara1455-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1455-grafico-check.svg
	./bin/ara1455 demo > /dev/null
	./bin/ara1455 map exemplo/objetos.json > /dev/null
clean:
	cargo clean
