import struct
import unittest
from windey import inspect_pe, execute


def fixture(value=42):
    b = bytearray(518)
    b[:2] = b'MZ'
    struct.pack_into('<I', b, 60, 64)
    b[64:68] = b'PE\0\0'
    struct.pack_into('<HHIIIHH', b, 68, 0x14c, 1, 0, 0, 0, 96, 2)
    struct.pack_into('<H', b, 88, 0x10b)
    struct.pack_into('<I', b, 104, 0x1000)
    struct.pack_into('<IIII', b, 192, 6, 0x1000, 6, 512)
    struct.pack_into('<I', b, 220, 0x60000020)
    b[512:518] = b'\xb8' + struct.pack('<I', value) + b'\xc3'
    return b


class LoaderTests(unittest.TestCase):
    def test_return(self):
        self.assertEqual(execute(fixture()), 42)
    def test_unsigned(self):
        self.assertEqual(execute(fixture(0xffffffff)), 0xffffffff)
    def test_entry(self):
        self.assertEqual(inspect_pe(fixture())['entry_rva'], 4096)
    def test_truncated(self):
        for n in range(518):
            with self.assertRaises(ValueError):
                execute(fixture()[:n])
    def test_bad_opcode(self):
        b = fixture(); b[512] = 0xcc
        with self.assertRaises(ValueError): execute(b)
    def test_bad_machine(self):
        b = fixture(); struct.pack_into('<H', b, 68, 0x8664)
        with self.assertRaises(ValueError): execute(b)
    def test_non_executable(self):
        b = fixture(); struct.pack_into('<I', b, 220, 0x40000040)
        with self.assertRaises(ValueError): execute(b)
    def test_entry_outside(self):
        b = fixture(); struct.pack_into('<I', b, 104, 0x2000)
        with self.assertRaises(ValueError): execute(b)
    def test_bad_directory_count(self):
        b = fixture(); struct.pack_into('<I', b, 180, 1)
        with self.assertRaises(ValueError): execute(b)
    def test_dll(self):
        b = fixture(); struct.pack_into('<H', b, 86, 0x2002)
        with self.assertRaises(ValueError): execute(b)


if __name__ == '__main__':
    unittest.main()
