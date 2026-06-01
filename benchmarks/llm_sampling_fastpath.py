from __future__ import annotations

import argparse
import csv
import importlib
import sys
from typing import Any, Callable


def greedy_argmax(torch: Any, logits: Any) -> Any:
    return torch.argmax(logits, dim=-1)


def topk_only(torch: Any, logits: Any, k: int) -> Any:
    return torch.topk(logits, k, dim=-1, sorted=False)


def full_softmax_multinomial(torch: Any, logits: Any) -> Any:
    probs = torch.softmax(logits, dim=-1)
    return torch.multinomial(probs, 1)


def topk_softmax_multinomial(torch: Any, logits: Any, k: int) -> Any:
    values, indices = torch.topk(logits, k, dim=-1, sorted=False)
    probs = torch.softmax(values, dim=-1)
    sampled_offsets = torch.multinomial(probs, 1)
    return indices.gather(1, sampled_offsets)


def top_p_sort_multinomial(torch: Any, logits: Any, p: float) -> Any:
    sorted_logits, sorted_indices = torch.sort(logits, descending=True, dim=-1)
    probs = torch.softmax(sorted_logits, dim=-1)
    remove = probs.cumsum(dim=-1) > p
    remove[..., 1:] = remove[..., :-1].clone()
    remove[..., 0] = False
    keep = ~remove
    filtered = probs * keep
    filtered = filtered / filtered.sum(dim=-1, keepdim=True)
    sampled_offsets = torch.multinomial(filtered, 1)
    return sorted_indices.gather(1, sampled_offsets)


def constrained_full_mask_multinomial(torch: Any, logits: Any, allowed_ids: Any) -> Any:
    ids = allowed_ids.unsqueeze(0).expand(logits.shape[0], -1)
    allowed_logits = logits.gather(1, ids)
    masked = torch.full_like(logits, float("-inf"))
    masked.scatter_(1, ids, allowed_logits)
    probs = torch.softmax(masked, dim=-1)
    return torch.multinomial(probs, 1)


def constrained_masked_fill_multinomial(torch: Any, logits: Any, allowed_mask: Any) -> Any:
    mask = allowed_mask.unsqueeze(0).expand(logits.shape[0], -1)
    masked = logits.masked_fill(~mask, float("-inf"))
    probs = torch.softmax(masked, dim=-1)
    return torch.multinomial(probs, 1)


def constrained_gather_multinomial(torch: Any, logits: Any, allowed_ids: Any) -> Any:
    ids = allowed_ids.unsqueeze(0).expand(logits.shape[0], -1)
    allowed_logits = logits.gather(1, ids)
    probs = torch.softmax(allowed_logits, dim=-1)
    sampled_offsets = torch.multinomial(probs, 1)
    return ids.gather(1, sampled_offsets)


def parse_ints(raw: str) -> list[int]:
    return [int(part) for part in raw.split(",") if part]


def parse_floats(raw: str) -> list[float]:
    return [float(part) for part in raw.split(",") if part]


def load_torch() -> tuple[Any, Any]:
    try:
        torch = importlib.import_module("torch")
    except ModuleNotFoundError as exc:
        raise RuntimeError("PyTorch is not installed; install torch to run this benchmark") from exc
    benchmark = importlib.import_module("torch.utils.benchmark")
    return torch, benchmark


def resolve_dtype(torch: Any, raw: str) -> Any:
    dtypes = {
        "float32": torch.float32,
        "fp32": torch.float32,
        "float16": torch.float16,
        "fp16": torch.float16,
        "bfloat16": torch.bfloat16,
        "bf16": torch.bfloat16,
    }
    try:
        return dtypes[raw]
    except KeyError as exc:
        expected = ", ".join(sorted(dtypes))
        raise ValueError(f"unknown dtype {raw!r}; expected one of {expected}") from exc


def make_logits(torch: Any, batch: int, vocab: int, device: str, dtype: Any, seed: int) -> Any:
    torch.manual_seed(seed)
    logits = torch.randn((batch, vocab), device=device, dtype=dtype)
    if device == "cuda":
        torch.cuda.synchronize()
    elif device == "mps":
        torch.mps.synchronize()
    return logits


def measure(
    benchmark: Any,
    torch: Any,
    label: str,
    fn: Callable[..., Any],
    logits: Any,
    kwargs: dict[str, Any],
    min_run_time: float,
    num_threads: int,
) -> float:
    timer = benchmark.Timer(
        stmt="fn(torch, logits, **kwargs)",
        globals={"fn": fn, "torch": torch, "logits": logits, "kwargs": kwargs},
        label="llm_sampling_fastpath",
        sub_label=f"batch={logits.shape[0]},vocab={logits.shape[1]}",
        description=label,
        num_threads=num_threads,
    )
    return timer.blocked_autorange(min_run_time=min_run_time).median


def run(args: argparse.Namespace) -> int:
    torch, benchmark = load_torch()
    if args.device == "cuda" and not torch.cuda.is_available():
        print("CUDA was requested but torch.cuda.is_available() is false", file=sys.stderr)
        return 2
    if args.device == "mps" and not (hasattr(torch.backends, "mps") and torch.backends.mps.is_available()):
        print("MPS was requested but torch.backends.mps.is_available() is false", file=sys.stderr)
        return 2

    dtype = resolve_dtype(torch, args.dtype)
    rows: list[dict[str, str]] = []
    for batch in parse_ints(args.batches):
        for vocab in parse_ints(args.vocabs):
            logits = make_logits(torch, batch, vocab, args.device, dtype, args.seed)
            cases: list[tuple[str, Callable[..., Any], dict[str, Any]]] = [
                ("greedy_argmax", greedy_argmax, {}),
                ("full_softmax_multinomial", full_softmax_multinomial, {}),
            ]
            for k in parse_ints(args.top_ks):
                if k <= vocab:
                    cases.append((f"topk_only_k{k}", topk_only, {"k": k}))
                    cases.append((f"topk_softmax_multinomial_k{k}", topk_softmax_multinomial, {"k": k}))
            for p in parse_floats(args.top_ps):
                cases.append((f"top_p_sort_multinomial_p{p:g}", top_p_sort_multinomial, {"p": p}))
            for allowed in parse_ints(args.allowed_sizes):
                if allowed <= vocab:
                    if args.allowed_mode == "prefix":
                        allowed_ids = torch.arange(allowed, device=args.device, dtype=torch.long)
                    else:
                        allowed_ids = torch.randperm(vocab, device=args.device, dtype=torch.long)[:allowed]
                    allowed_mask = torch.zeros(vocab, device=args.device, dtype=torch.bool)
                    allowed_mask[allowed_ids] = True
                    cases.append(
                        (
                            f"constrained_full_mask_allowed{allowed}",
                            constrained_full_mask_multinomial,
                            {"allowed_ids": allowed_ids},
                        )
                    )
                    cases.append(
                        (
                            f"constrained_masked_fill_allowed{allowed}",
                            constrained_masked_fill_multinomial,
                            {"allowed_mask": allowed_mask},
                        )
                    )
                    cases.append(
                        (
                            f"constrained_gather_allowed{allowed}",
                            constrained_gather_multinomial,
                            {"allowed_ids": allowed_ids},
                        )
                    )

            for name, fn, kwargs in cases:
                seconds = measure(
                    benchmark,
                    torch,
                    name,
                    fn,
                    logits,
                    kwargs,
                    args.min_run_time,
                    args.num_threads,
                )
                rows.append(
                    {
                        "device": args.device,
                        "dtype": args.dtype,
                        "batch": str(batch),
                        "vocab": str(vocab),
                        "case": name,
                        "median_us": f"{seconds * 1_000_000:.3f}",
                        "batch_items_per_s": f"{batch / seconds:.3f}",
                    }
                )

    out = open(args.out, "w", newline="") if args.out else sys.stdout
    try:
        writer = csv.DictWriter(out, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)
    finally:
        if args.out:
            out.close()
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Benchmark LLM decoding selection fast paths.")
    parser.add_argument("--device", default="cpu", choices=["cpu", "cuda", "mps"])
    parser.add_argument("--dtype", default="float32")
    parser.add_argument("--batches", default="1,4,16")
    parser.add_argument("--vocabs", default="32000,128000")
    parser.add_argument("--top-ks", default="1,10,50")
    parser.add_argument("--top-ps", default="0.9,0.95")
    parser.add_argument("--allowed-sizes", default="16,64,256")
    parser.add_argument("--allowed-mode", default="prefix", choices=["prefix", "random"])
    parser.add_argument("--min-run-time", type=float, default=0.2)
    parser.add_argument("--num-threads", type=int, default=1)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--out", default=None)
    args = parser.parse_args(argv)
    try:
        return run(args)
    except RuntimeError as exc:
        print(str(exc), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
