"""What holds the large byte arrays of a Java heap dump: heap.py DUMP. Prints class names and sizes, never what is in them."""
import collections, struct, sys

SIZES = {2: 0, 4: 1, 5: 2, 6: 4, 7: 8, 8: 1, 9: 2, 10: 4, 11: 8}
LEAST, LEVELS = 1024, 5
data = memoryview(open(sys.argv[1], "rb").read())
start = bytes(data[:64]).index(b"\0") + 1
word = struct.unpack_from(">I", data, start)[0]
SIZES[2] = word
ID = ">Q" if word == 8 else ">I"


def ident(at):
    return struct.unpack_from(ID, data, at)[0]


strings, names, spans = {}, {}, []
at = start + 12
while at < len(data):
    tag, _, length = struct.unpack_from(">BII", data, at)
    at += 9
    if tag == 1:
        strings[ident(at)] = (at + word, at + length)
    elif tag == 2:
        names[ident(at + 4)] = ident(at + 8 + word)
    elif tag in (0x0C, 0x1C):
        spans.append((at, at + length))
    at += length


def name(of):
    span = strings.get(names.get(of))
    return bytes(data[span[0] : span[1]]).decode("utf-8", "replace").replace("/", ".") if span else "?"


ROOTS = {0xFF: word, 1: 2 * word, 2: word + 8, 3: word + 8, 4: word + 4, 5: word, 6: word + 4, 7: word, 8: word + 8}
parents, fields, statics = {}, {}, {}


def walk(instance=None, objects=None, primitives=None):
    for at, end in spans:
        while at < end:
            tag = data[at]
            at += 1
            if tag in ROOTS:
                at += ROOTS[tag]
            elif tag == 0x20:
                of = ident(at)
                parents[of] = ident(at + word + 4)
                at += 7 * word + 8
                count = struct.unpack_from(">H", data, at)[0]
                at += 2
                for _ in range(count):
                    at += 3 + SIZES[data[at + 2]]
                count = struct.unpack_from(">H", data, at)[0]
                at += 2
                held = []
                for _ in range(count):
                    kind = data[at + word]
                    if kind == 2:
                        held.append(ident(at + word + 1))
                    at += word + 1 + SIZES[kind]
                statics[of] = held
                count = struct.unpack_from(">H", data, at)[0]
                at += 2
                fields[of] = [data[at + i * (word + 1) + word] for i in range(count)]
                at += count * (word + 1)
            elif tag == 0x21:
                length = struct.unpack_from(">I", data, at + 2 * word + 4)[0]
                if instance:
                    instance(ident(at), ident(at + word + 4), at + 2 * word + 8)
                at += 2 * word + 8 + length
            elif tag == 0x22:
                count = struct.unpack_from(">I", data, at + word + 4)[0]
                if objects:
                    objects(ident(at), ident(at + word + 8), at + 2 * word + 8, count)
                at += 2 * word + 8 + count * word
            elif tag == 0x23:
                count, kind = struct.unpack_from(">IB", data, at + word + 4)
                if primitives:
                    primitives(ident(at), kind, count)
                at += word + 9 + count * SIZES[kind]
            else:
                raise SystemExit(f"This heap dump holds a record {tag:#x} that heap.py does not know.")


arrays = {}
walk(primitives=lambda of, kind, count: kind == 8 and count >= LEAST and arrays.__setitem__(of, count))
references = {}


def layout(of):
    if of not in references:
        offsets, offset, step = [], 0, of
        while step:
            for kind in fields.get(step, ()):
                if kind == 2:
                    offsets.append(offset)
                offset += SIZES[kind]
            step = parents.get(step, 0)
        references[of] = offsets
    return references[of]


# Each array goes up through the first thing found to hold it, and what holds that.
chains = {of: ("", of) for of in arrays}
for _ in range(LEVELS):
    wanted = collections.defaultdict(list)
    for array, (_, top) in chains.items():
        if top:
            wanted[top].append(array)
    found = {}

    def instance(of, kind, at):
        for offset in layout(kind):
            to = ident(at + offset)
            if to in wanted and to not in found:
                found[to] = (name(kind), of)

    def objects(of, kind, at, count):
        for to in struct.unpack_from(f">{count}{ID[1]}", data, at):
            if to in wanted and to not in found:
                found[to] = (name(kind), of)

    walk(instance, objects)
    for kind, held in statics.items():
        for to in held:
            if to in wanted and to not in found:
                found[to] = ("static " + name(kind), 0)
    for to, held in wanted.items():
        step, above = found.get(to, ("(nothing but the stack)", 0))
        for array in held:
            chains[array] = (chains[array][0] + " < " + step, above)
totals = collections.defaultdict(lambda: [0, 0])
for array, (chain, _) in chains.items():
    totals[chain][0] += arrays[array]
    totals[chain][1] += 1
print(f"{sum(arrays.values()) / 1048576:.1f} MB in {len(arrays)} byte arrays of a kilobyte or more")
for chain, (size, count) in sorted(totals.items(), key=lambda item: -item[1][0])[:14]:
    print(f"{size / 1048576:6.1f} MB {count:6}x{chain}")
