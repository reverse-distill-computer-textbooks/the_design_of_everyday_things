"""Shortest keyboard-focus effort on fixed rectangular layouts."""
from collections import deque
from itertools import permutations, product

KEYS = ((-1,0), (1,0), (0,-1), (0,1))
TASKS = ("zoom-in", "zoom-out", "reset", "fit")


def next_cell(cell, key, width, height):
    x,y = cell[0]+key[0], cell[1]+key[1]
    return (x,y) if 0<=x<width and 0<=y<height else cell


def steps(start, target, width, height):
    queue, seen = deque([(start,0)]), {start}
    while queue:
        cell, n = queue.popleft()
        if cell == target:
            return n
        for key in KEYS:
            nxt = next_cell(cell,key,width,height)
            if nxt not in seen:
                queue.append((nxt,n+1))
                seen.add(nxt)
    raise ValueError("target outside the layout")


def main():
    pairs = layouts = 0
    for w,h in ((4,1),(2,2),(1,4)):
        cells = [(x,y) for y in range(h) for x in range(w)]
        for a,b in product(cells,repeat=2):
            assert steps(a,b,w,h)==abs(a[0]-b[0])+abs(a[1]-b[1])
            pairs += 1
        scores=[]
        for order in permutations(cells):
            pos = dict(zip(TASKS,order))
            traces = (("zoom-in","zoom-out",6),("reset","fit",3),("fit","zoom-in",1))
            score = sum(wt*steps(pos[a],pos[b],w,h) for a,b,wt in traces)
            scores.append(score)
            layouts += 1
        # Each pair costs at least one press, and a layout attains this bound.
        assert min(scores)==10
        print(f"{w}x{h}: weighted effort from {min(scores)} to {max(scores)}")
    assert next_cell((3,0),(1,0),4,1)==(3,0)
    print(f"{pairs} shortest-path comparisons and {layouts} label assignments verified")


if __name__ == "__main__":
    main()
