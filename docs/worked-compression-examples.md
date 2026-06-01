# Worked PAPR Compression Examples

## Purpose

This note gives explicit small graphs where we know:

- the greedy path,
- the optimal path,
- which local subpaths can be compressed,
- which repair window sizes succeed or fail.

These examples are intentionally small enough to check by hand before writing a
benchmark harness.

## Example 1: Local Shortcuts Along A Greedy Chain

### Graph

Nodes:

```text
s, a, b, c, d, e, f, g, h, t, x, y, z
```

Edges and costs:

```text
s-a 1
a-b 1
b-c 1
c-d 1
d-e 1
e-f 1
f-g 1
g-h 1
h-t 1

s-x 1
x-c 1
c-y 1
y-f 1
f-z 1
z-t 1
```

Shape:

```text
s--a--b--c--d--e--f--g--h--t
|        |        |        |
x--------+        z--------+
         \        /
          y------+
```

### Greedy Path

Assume greedy follows the visible chain:

```text
P0 = s,a,b,c,d,e,f,g,h,t
cost(P0) = 9
```

### Optimal Path

The optimal path uses three shortcuts:

```text
P* = s,x,c,y,f,z,t
cost(P*) = 6
```

### Compression With Width 2

Width 2 means intervals spanning two path edges:

```text
(s,b), (a,c), (b,d), (c,e), ...
```

No width-2 interval has a cheaper alternative in this graph.

Result:

```text
P1 = P0
cost(P1) = 9
gain = 0
```

Diagnosis:

```text
p_2 = 0
```

Small windows prove local optimality but miss the real shortcuts.

### Compression With Width 3

Candidate intervals:

```text
(s,c): old s-a-b-c cost 3, repair s-x-c cost 2, gain 1
(c,f): old c-d-e-f cost 3, repair c-y-f cost 2, gain 1
(f,t): old f-g-h-t cost 3, repair f-z-t cost 2, gain 1
```

These intervals do not overlap, so weighted interval scheduling selects all
three.

After repair:

```text
P1 = s,x,c,y,f,z,t
cost(P1) = 6
total selected gain = 3
```

### Lesson

This is the clean success case:

```text
positive repair density at width 3 is high
selected repairs do not conflict
PAPR reaches the optimal path
```

## Example 2: Larger Window Needed Before Gain Appears

### Graph

Nodes:

```text
s, a, b, c, d, e, t, p, q, r, u
```

Edges and costs:

```text
s-a 1
a-b 1
b-c 1
c-d 1
d-e 1
e-t 1

s-p 1
p-q 1
q-r 1
r-u 1
u-t 1
```

There are two routes:

```text
top:    s-a-b-c-d-e-t  cost 6
bottom: s-p-q-r-u-t    cost 5
```

Shape:

```text
s--a--b--c--d--e--t
 \                 /
  p---q---r---u---
```

### Greedy Path

Assume greedy chooses the top path:

```text
P0 = s,a,b,c,d,e,t
cost(P0) = 6
```

### Optimal Path

```text
P* = s,p,q,r,u,t
cost(P*) = 5
```

### Compression With Width 2 Or 3

Example width-3 intervals:

```text
(s,c): old s-a-b-c cost 3
(a,d): old a-b-c-d cost 3
(b,e): old b-c-d-e cost 3
(c,t): old c-d-e-t cost 3
```

No alternative route connects those same endpoints cheaply, because the bottom
route only rejoins at `t`.

Result:

```text
gain = 0
```

### Compression With Full Width 6

Interval:

```text
(s,t): old s-a-b-c-d-e-t cost 6
```

Exact repair finds:

```text
s-p-q-r-u-t cost 5
```

Result:

```text
P1 = s,p,q,r,u,t
cost(P1) = 5
gain = 1
```

### Lesson

This graph has a useful repair, but only at large width:

```text
p_2 = 0
p_3 = 0
p_6 > 0
```

If the largest affordable exact repair is too small, PAPR cannot improve the
path even though the global optimum is nearby.

## Example 3: Small Repairs Can Block A Better Multiscale Choice

### Graph

Nodes:

```text
s, a, b, c, d, e, f, g, h, t, x1, x2, y1, y2
```

Greedy chain edges:

```text
s-a 1
a-b 1
b-c 1
c-d 1
d-e 1
e-f 1
f-g 1
g-h 1
h-t 1
```

Small shortcut edges:

```text
s-x1 1
x1-c 1       # s to c costs 2 instead of 3
c-x2 1
x2-f 1       # c to f costs 2 instead of 3
f-y1 1
y1-t 1       # f to t costs 2 instead of 3
```

Large shortcut edges:

```text
s-y2 1
y2-f 1       # s to f costs 2 instead of 6
f-t 2        # f to t costs 2 instead of 3
```

### Greedy Path

```text
P0 = s,a,b,c,d,e,f,g,h,t
cost(P0) = 9
```

### Optimal Path

```text
P* = s,y2,f,t
cost(P*) = 4
```

### Small-To-Large Sequential Compression

First apply all width-3 repairs:

```text
(s,c): old cost 3, repair cost 2, gain 1
(c,f): old cost 3, repair cost 2, gain 1
(f,t): old cost 3, repair cost 2, gain 1
```

After committing them:

```text
P1 = s,x1,c,x2,f,y1,t
cost(P1) = 6
```

Now the path has different anchors. A later repair can still improve `(s,f)` if
the algorithm tests that interval on the new path:

```text
old s-x1-c-x2-f cost 4
repair s-y2-f cost 2
gain 2
```

After that:

```text
P2 = s,y2,f,y1,t
cost(P2) = 4
```

In this particular graph, small-to-large still reaches optimum, but it takes two
epochs.

### Same-Epoch Multiscale Compression

If width 3 and width 6 are tested before committing, the candidate set includes:

```text
(s,c): gain 1
(c,f): gain 1
(f,t): gain 1
(s,f): old cost 6, repair cost 2, gain 4
```

Weighted interval scheduling chooses:

```text
(s,f) gain 4
(f,t) gain 1 or f-t direct gain 1
```

After one epoch:

```text
P1 = s,y2,f,t
cost(P1) = 4
```

### Lesson

Both schedules can be monotone, but multiscale selection reaches the better
compression faster:

```text
small-to-large: 2 epochs
multiscale:     1 epoch
```

This is why the mathematically cleaner strategy is:

```text
discover repairs at all affordable widths first
then select the best compatible set
then commit
```

## Example 4: Fixed Anchor Failure

### Graph

Nodes:

```text
s, a, b, c, d, e, t, x, y, z
```

Edges and costs:

```text
s-a 1
a-b 1
b-c 1
c-d 1
d-e 1
e-t 1

s-x 1
x-y 1
y-z 1
z-t 1
```

Shape:

```text
s--a--b--c--d--e--t
 \                 /
  x-------y-------z
```

### Greedy Path

```text
P0 = s,a,b,c,d,e,t
cost(P0) = 6
```

### Optimal Path

```text
P* = s,x,y,z,t
cost(P*) = 4
```

### Bad Fixed Segmentation

Suppose fixed anchored repair chooses anchors:

```text
s, c, t
```

Then it solves:

```text
s -> c
c -> t
```

But the optimal path avoids `c`. Therefore the algorithm is restricted to paths
that still pass through `c`.

Best anchored result:

```text
s,a,b,c,d,e,t
cost = 6
```

or, if there are local shortcuts near either side, it may improve slightly, but
it cannot select:

```text
s,x,y,z,t
```

because that path does not contain `c`.

### Sliding Window Or Full Repair

If the algorithm tests the full interval:

```text
(s,t)
```

then exact repair finds:

```text
s,x,y,z,t
cost = 4
```

### Lesson

This is the core anchor problem:

```text
fixed anchors define a restricted search space
if the optimal path avoids an anchor, fixed anchored repair cannot recover it
```

Sliding windows reduce this risk because not every repair forces the same
internal anchors.

## Example 5: Overlapping Positive Repairs

### Graph

Greedy chain:

```text
s--1--2--3--4--5--6--t
```

Chain edge costs are all `1`, so:

```text
cost(P0) = 7
```

Shortcut repairs:

```text
s-A-3      cost 2 instead of 3, gain 1
1-B-4      cost 2 instead of 3, gain 1
2-C-5      cost 2 instead of 3, gain 1
s-D-5      cost 2 instead of 5, gain 3
3-E-t      cost 2 instead of 4, gain 2
```

### Candidate Repairs

As intervals on the greedy path:

```text
(s,3): gain 1
(1,4): gain 1
(2,5): gain 1
(s,5): gain 3
(3,t): gain 2
```

### Incorrect Merge Intuition

Raw gain sum is:

```text
1 + 1 + 1 + 3 + 2 = 8
```

But these repairs overlap, so the algorithm cannot apply all of them.

If the implementation tests every interval of widths 3, 4, and 5, exact repair
also discovers composite positive repairs such as `(s,4)` through `B` or `(2,t)`
through `E`. In that full candidate set the raw gain is higher, but the selected
compatible gain is still only `3`.

### Correct Weighted Interval Selection

Compatible choices include:

```text
(s,3) + (3,t) = gain 3
(s,5)         = gain 3
(1,4) only    = gain 1
(2,5) only    = gain 1
```

Best selected gain is:

```text
G* = 3
```

Possible final path:

```text
s,A,3,E,t
cost = 4
```

or:

```text
s,D,5,6,t
cost = 4
```

### Lesson

Positive repair density alone is not enough. The selected gain is what matters:

```text
raw positive repairs = 5
selected compatible repairs = 1 or 2
selected gain = 3
```

This is why the merge step is mathematically part of the algorithm, not a
cleanup detail.

## Summary Table

```text
example | greedy cost | optimal cost | small windows | large/multiscale windows
--------|-------------|--------------|---------------|-------------------------
1       | 9           | 6            | succeeds at 3 | reaches optimum
2       | 6           | 5            | fails         | full width succeeds
3       | 9           | 4            | improves      | faster optimum
4       | 6           | 4            | anchor fails  | full/sliding succeeds
5       | 7           | 4            | many positives| merge limits selected gain
```

These examples separate the main causes of success and failure:

```text
positive repair density
repair window size
anchor restriction
overlap conflict
selected gain
```
