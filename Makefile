llama-cli:;nix run . -- cli -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
llama-serve:;nix run . -- serve -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
2026-12-08_14-51-47_conv_c3e194d0_ridgewood_downtown_marketing_strategy.md:2026-12-08_14-51-47_conv_c3e194d0_ridgewood_downtown_marketing_strategy.jsonl;cat 2026-12-08_14-51-47_conv_c3e194d0_ridgewood_downtown_marketing_strategy.jsonl | nix run ./jsonl2md/ > 2026-12-08_14-51-47_conv_c3e194d0_ridgewood_downtown_marketing_strategy.md

