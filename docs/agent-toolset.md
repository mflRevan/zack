# Agent toolset: measured

How much an agent pays, in time and in context, for typical mail tasks through zack's CLI,
before and after the agent-toolset work (lean output, digested bodies, query selection, batch,
brief, CLI calls forwarded to a running `zack serve`).

## Method

`scripts/bench.py` seeds a throwaway profile with simulated mail (`zack dev seed`: 3 accounts,
~1,800 messages, deterministic), then runs each task as an agent would, as a sequence of CLI
calls. It records wall time per call (median of 3 fresh runs) and the bytes of output the agent
has to read; tokens are estimated as characters / 4. Steps that stand in for knowledge the
agent already has are not counted. Latency is simulated per server round trip by the `sim`
backend (`--latency`); 40 ms is a typical round trip to a mail provider.

- **baseline**: the CLI before this work (`list`, `thread` + `read` per message, `move` with ids
  picked from a full listing). The agent's judgement (which senders are newsletters) is stood in
  for by address heuristics, since the old output had no such facts.
- **lean**: `brief`, `thread --bodies`, `--format tsv`, `count`, `move --query`.
- **+ serve**: the same, with `zack serve` running, so calls run in it with warm sessions.

```sh
python scripts/bench.py --zack <baseline zack> --variant baseline --latency 40
python scripts/bench.py --variant lean --latency 40 [--serve]
```

## Results

Whole session (6 tasks), raw data in `docs/bench/*.json`:

| variant | calls | output | ~tokens | time @ 0 ms | time @ 40 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| baseline | 13 | 801 KB | 200,340 | 0.50 s | 2.62 s |
| lean | 6 | 17 KB | 4,314 | 0.46 s | 1.46 s |
| lean + serve | 6 | 17 KB | 4,314 | 0.42 s | 1.14 s |

46× less output to read, half the calls, 2.3× faster on a 40 ms link.

Per task at 40 ms (calls · seconds · ~tokens):

| task | baseline | lean + serve | what changed |
| --- | --- | --- | --- |
| orient ("what's new?") | 3 · 0.85 · 6,193 | 1 · 0.39 · 1,429 | `brief`: syncs inbox + sent of all accounts at once; lists and notifications one row per sender |
| read a long thread | 5 · 0.88 · 2,301 | 1 · 0.22 · 351 | `thread --bodies`: each message's new text, quotes/signatures/disclaimers cut |
| follow-ups | 1 · 0.03 · 17,802 | 1 · 0.02 · 882 | lean rows, `--format tsv`, 30 rows by default |
| search | 1 · 0.02 · 6,493 | 1 · 0.02 · 1,638 | lean rows, `--format tsv` |
| count unread newsletters | 1 · 0.02 · 44,176 | 1 · 0.02 · 8 | `count 'in:inbox is:unread -kind:personal'` instead of listing everything |
| archive newsletters | 2 · 0.83 · 123,375 | 1 · 0.48 · 6 | `move --query`: no listing, accounts in parallel, warm sessions |

## Notes

- The archive step indexes the moved mail at its destination right away (so `in:archive`,
  custom inboxes and changeset links are correct immediately). That costs a destination sync
  per account; most of the remaining 0.3 s is local indexing of ~600 moved messages.
- Forwarding to `zack serve` saves process start-up and, above all, logins: a real IMAP login
  over TLS is several round trips (the sim charges 3). The gain grows with real providers.
- Token counts are estimates (characters / 4); the ratios are what matter.
