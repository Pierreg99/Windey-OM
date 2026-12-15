"""Windey reference loader: bounded synthetic x86 PE32 execution only."""
import argparse
import struct
from pathlib import Path

MAX_FILE = 16 * 1024 * 1024


def inspect_pe(data):
    def read(fmt, off):
        if off < 0 or off + struct.calcsize(fmt) > len(data):
            raise ValueError('truncated PE')
        return struct.unpack_from(fmt, data, off)
    if len(data) > MAX_FILE or data[:2] != b'MZ':
        raise ValueError('invalid DOS header or file limit')
    pe, = read('<I', 0x3c)
    if pe < 64 or data[pe:pe+4] != b'PE\0\0':
        raise ValueError('invalid PE signature')
    machine, count, _, _, _, opt_size, flags = read('<HHIIIHH', pe+4)
    opt = pe+24
    if machine != 0x14c or not 1 <= count <= 96 or flags & 0x2000 or not flags & 2:
        raise ValueError('only executable x86 PE32 supported')
    if opt_size < 96 or opt+opt_size+40*count > len(data) or read('<H', opt)[0] != 0x10b:
        raise ValueError('invalid PE32 optional header')
    entry, = read('<I', opt+16)
    dirs, = read('<I', opt+92)
    if dirs > 16 or 96+8*dirs > opt_size:
        raise ValueError('invalid directory count')
    if any(read('<II', opt+96+8*i) != (0, 0) for i in range(dirs)):
        raise ValueError('data directories unsupported')
    matches = []
    for i in range(count):
        s = opt+opt_size+40*i
        vs, va, raw_size, raw = read('<IIII', s+8)
        characteristics, = read('<I', s+36)
        if raw_size and (raw < opt+opt_size+40*count or raw+raw_size > len(data)):
            raise ValueError('invalid section bounds')
        if va <= entry < va+max(vs, raw_size):
            delta = entry-va
            if delta >= min(vs, raw_size) or not characteristics & 0x20000000:
                raise ValueError('entry is not file-backed executable code')
            matches.append((raw+delta, min(vs, raw_size)-delta))
    if len(matches) != 1:
        raise ValueError('missing or ambiguous entry')
    offset, available = matches[0]
    return {'machine': 'x86', 'entry_rva': entry, 'offset': offset, 'available': available}


def execute(data):
    info = inspect_pe(data)
    off = info['offset']
    if info['available'] < 6 or data[off] != 0xb8 or data[off+5] != 0xc3:
        raise ValueError('unsupported instruction sequence; expected MOV EAX, imm32; RET')
    return struct.unpack_from('<I', data, off+1)[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['inspect', 'run-demo'])
    parser.add_argument('file', type=Path)
    args = parser.parse_args()
    try:
        with args.file.open('rb') as f:
            data = f.read(MAX_FILE+1)
        print(inspect_pe(data) if args.mode == 'inspect' else execute(data))
    except (OSError, ValueError) as exc:
        parser.exit(2, f'windey: {exc}\n')


if __name__ == '__main__':
    main()
