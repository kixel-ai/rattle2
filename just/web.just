# The WebAssembly of `mir2llvm`.

# Test the web packages of `mir2llvm`, or only the tests with this name.
[group('test')]
[positional-arguments]
web-test *args:
    just llvm-web {{ args }}

# Compare mir2llvm WebAssembly with mir2rs and moq/js. With web, time receive and publish loops through streams and WebCodecs.
[group('bench')]
web-bench *web:
    rattle/snek.sh upstream parity/wire
    nix develop .#llvm --command quest gate mir2llvm/bench/run.py {{ web }}

# Serve the website at http://localhost:8788.
[group('core')]
site:
    python3 -m http.server 8788 --bind 127.0.0.1 --directory site/public

# Publish the website to https://snek.kixel.me, given a `CLOUDFLARE_API_TOKEN`. A change to it on `main` does this by itself.
[group('core')]
deploy-site: docs
    nix shell --inputs-from . nixpkgs#wrangler -c wrangler deploy --config site/wrangler.jsonc
