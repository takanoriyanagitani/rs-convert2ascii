#!/bin/sh

WASM="./rs-convert2ascii.wasm"

input=./sample.d/non-ascii.txt

geninput(){
	echo generating input text...

	mkdir -p ./sample.d

	echo 'hello, world' |
		OLLAMA_HOST=127.0.0.1:11434 \
		ollama \
			run \
			--verbose \
			translategemma:4b-it-q4_K_M \
			'convert the English sentence to Japanese' |
		cat > "${input}"
}

test -f "${input}" || geninput

# note: won't work well for some input, especially Japanese.
cat "${input}" |
	wasmtime run \
		"${WASM}" \
		--str-for-unknown="[?]" \
