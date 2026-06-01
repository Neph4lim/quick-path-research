# AI Stack Fast-Path Benchmark Target

Date: 2026-05-18

## Selected Target

The best first target is the LLM decoding selection path:

```text
logits -> filtering/top-k/top-p/constraints -> sampling or argmax
```

This path is a better first benchmark than matmul, attention, or compiler
scheduling because it is:

- central to LLM inference,
- exposed through PyTorch operators,
- used by Hugging Face generation and serving engines,
- easy to isolate with a microbenchmark,
- easy to validate end-to-end with existing LLM serving benchmarks.

The concrete PyTorch primitives to measure first are:

- `torch.topk`
- `torch.softmax`
- `torch.multinomial`
- `torch.sort` / `cumsum` in top-p filtering
- `gather` / `scatter` when generation is constrained to a small candidate set

## Hypothesis

For LLM decoding steps with small batch sizes and large vocabularies, specialized
fast paths can beat generic full-vocabulary filtering.

The most promising fast path is constrained candidate sampling:

```text
baseline:  build/process a full vocab-sized logits mask
fast path: gather only allowed token logits, sample in that compact domain
```

This matters for:

- structured output generation,
- grammar-constrained decoding,
- tool-call or JSON-constrained decoding,
- prefix-allowed token functions,
- small top-k decoding.

Hugging Face's generation API exposes this class of controls directly through
parameters such as `do_sample`, `top_k`, `top_p`, `min_p`, `typical_p`, bad-word
filters, suppression filters, and assisted decoding settings.

## Benchmark Surfaces

### 1. Microbenchmark: PyTorch Operator Path

Use `benchmarks/llm_sampling_fastpath.py` in this repo.

It compares:

- greedy `argmax`,
- `topk`,
- full softmax plus multinomial,
- top-k softmax plus multinomial,
- full-sort top-p sampling,
- constrained full-vocab mask sampling,
- constrained gather-first sampling.

Example command on a PyTorch machine:

```text
python3 benchmarks/llm_sampling_fastpath.py \
  --device cuda \
  --dtype float16 \
  --batches 1,4,16 \
  --vocabs 32000,128000,256000 \
  --top-ks 1,10,50 \
  --top-ps 0.9,0.95 \
  --allowed-sizes 16,64,256 \
  --min-run-time 0.5
```

Primary metrics:

- median microseconds per decoding step,
- rows/sec or batch items/sec,
- speedup of gather-first constrained sampling over full-vocab masking.

Falsification criteria:

- less than 1.2x microbenchmark improvement on realistic vocab sizes,
- improvement disappears for batch sizes used by serving engines,
- numerical or sampling semantics cannot be preserved.

### 2. PyTorch Native Benchmark Suite

If the microbenchmark is positive, port the relevant case into PyTorch's operator
benchmark suite. PyTorch's operator benchmark supports eager/JIT operator timing,
user-defined input shapes, and CPU/GPU CI tracking.

Useful source:

```text
https://raw.githubusercontent.com/pytorch/pytorch/main/benchmarks/operator_benchmark/README.md
https://docs.pytorch.org/docs/2.12/generated/torch.topk.html
https://docs.pytorch.org/docs/2.12/generated/torch.multinomial.html
```

### 3. TorchBench / Model-Level Check

If the operator-level result is positive, run TorchBench or a custom
`userbenchmark` around a decoder-only generation loop. TorchBench is the PyTorch
project's model benchmark collection and supports custom user benchmarks.

Useful source:

```text
https://huggingface.co/docs/transformers/main_classes/text_generation
https://github.com/pytorch/benchmark
```

### 4. vLLM End-to-End Check

For serving impact, validate with vLLM:

```text
vllm bench latency
vllm bench throughput
vllm bench serve
```

The target workload should include structured-output or constrained decoding,
not only unconstrained text completion.

Useful source:

```text
https://docs.vllm.ai/en/stable/api/vllm/benchmarks/
```

## Decision Rule

Continue toward a library contribution only if both conditions hold:

1. Microbenchmark: constrained gather-first sampling is materially faster than
   full-vocab masking on large vocabularies.
2. End-to-end: the fast path improves decode-step latency or serving throughput
   by at least 3-5% in a realistic constrained generation workload.

Reject or reframe if the model forward pass dominates so heavily that sampling
improvements do not move user-visible latency.

## Why This Is More Plausible Than A General Pathfinding Contribution

The current Quick Path/PAPR work is about graph path repair. A direct shortest
path contribution to PyTorch is unlikely because PyTorch is not primarily a graph
search library. A fast path contribution to the LLM decoding path is more
plausible:

- it is algorithmic,
- it has a tight hot loop,
- it has clear baselines,
- it can be benchmarked without modifying PyTorch first,
- a successful result can later be moved into PyTorch, Transformers, or vLLM.
