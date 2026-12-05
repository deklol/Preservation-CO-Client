"""Independent synthetic compatibility oracle; run in the Rust Docker image.

Python's modular arithmetic supplies DH; system OpenSSL supplies Blowfish.
All exponents, identities and tokens here are public test constants, never captures.
No original executable or crypto DLL is loaded. Output is create-new only.
"""
import base64
import ctypes as c
import ctypes.util
import hashlib
import json
from pathlib import Path
import struct
import sys


EMBEDDED_P = "E7A69EBDF105F2A6BBDEAD7E798F76A209AD73FB466431E2E7352ED262F8C558F10BEFEA977DE9E21DCEE9B04D245F300ECCBBA03E72630556D011023F9E857F"
CLIENT_SHA = "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89"


class BFKey(c.Structure):
    _fields_ = [("p", c.c_uint32 * 18), ("s", c.c_uint32 * 1024)]


lib = c.CDLL(ctypes.util.find_library("crypto"))
lib.BF_set_key.argtypes = [c.POINTER(BFKey), c.c_int, c.c_void_p]
lib.BF_set_key.restype = None
lib.BF_cfb64_encrypt.argtypes = [c.c_void_p, c.c_void_p, c.c_long, c.POINTER(BFKey), c.c_void_p, c.POINTER(c.c_int), c.c_int]
lib.BF_cfb64_encrypt.restype = None
lib.BF_ecb_encrypt.argtypes = [c.c_void_p, c.c_void_p, c.POINTER(BFKey), c.c_int]
lib.BF_ecb_encrypt.restype = None
lib.OpenSSL_version.argtypes = [c.c_int]
lib.OpenSSL_version.restype = c.c_char_p


def schedule(key):
    result = BFKey()
    lib.BF_set_key(c.byref(result), len(key), c.create_string_buffer(key))
    return result


def encrypt(key, iv, chunks):
    state = schedule(key)
    feedback = c.create_string_buffer(iv, 8)
    offset = c.c_int(0)
    result = []
    for chunk in chunks:
        output = c.create_string_buffer(len(chunk))
        lib.BF_cfb64_encrypt(c.create_string_buffer(chunk), output, len(chunk), c.byref(state), feedback, c.byref(offset), 1)
        result.append(output.raw)
    return b"".join(result)


def integer_hex(value):
    text = format(value, "X")
    return ("0" + text if len(text) % 2 else text)


def field(value):
    return struct.pack("<I", len(value)) + value


def dh_parameters(pem):
    # Exact short-form DER used by the frozen native 512-bit DH parameters.
    der = base64.b64decode("".join(pem.decode("ascii").splitlines()[1:-1]), validate=True)
    if der[:2] != bytes([0x30, len(der) - 2]):
        raise ValueError("Unexpected native DH DER sequence")
    values = []
    offset = 2
    for _ in range(2):
        if offset + 2 > len(der) or der[offset] != 2:
            raise ValueError("Missing native DH integer")
        length = der[offset + 1]
        offset += 2
        raw = der[offset:offset + length]
        if length == 0 or len(raw) != length or raw[0] & 0x80:
            raise ValueError("Invalid native DH integer")
        values.append(int.from_bytes(raw, "big"))
        offset += length
    if offset != len(der) or values[0].bit_length() != 512 or values[1] != 5:
        raise ValueError("Unexpected native DH parameters")
    return values


def vector(name, p, g, explicit, short):
    server_private = 1 if short else int.from_bytes(hashlib.sha256(b"5065 public server fixture").digest(), "big")
    client_private = 1 if short else int.from_bytes(hashlib.sha256(b"5065 public client fixture").digest(), "big")
    server_public = pow(g, server_private, p)
    client_public = pow(g, client_private, p)
    secret = pow(server_public, client_private, p)
    assert secret == pow(client_public, server_private, p)
    minimal = secret.to_bytes((secret.bit_length() + 7) // 8, "big")
    width = (p.bit_length() + 7) // 8
    assert len(minimal) == (1 if short else width)
    key = minimal.ljust(width, b"\x00")
    s2c_iv = bytes.fromhex("0102030405060708")
    c2s_iv = bytes.fromhex("f1e2d3c4b5a69788")
    junk = b"PUBLIC00" if explicit else b"PUBLIC0"
    hello = bytes.fromhex("01030507090b0d0f111315") + b"\0" * 4
    hello += field(junk) + field(s2c_iv) + field(c2s_iv)
    if explicit:
        hello += field(integer_hex(p).encode()) + field(integer_hex(g).encode())
    hello += field(integer_hex(server_public).encode()) + b"TQServer"
    hello = hello[:11] + struct.pack("<I", len(hello) - 11) + hello[15:]
    reply = b"PUBLIC!" + b"\0" * 4 + field(b"PUBLIC-JUNK") + field(integer_hex(client_public).encode()) + b"TQClient"
    reply = reply[:7] + struct.pack("<I", len(reply) - 7) + reply[11:]
    admission = struct.pack("<HHIIH2s6sHI", 28, 1052, 0x12345678, 0x90ABCDEF, 123, b"EN", b"PUBLIC", 0, 0x11223344)
    walk = struct.pack("<HHIBBH", 12, 1005, 0x12345678, 0xAF, 1, 0)
    action = struct.pack("<HHIIIHHHH", 24, 1010, 0x01020304, 0x12345678, 1002, 430, 380, 6, 74)
    user_info = struct.pack("<HHIIHIIQ", 0, 1006, 0x12345678, 1003, 910, 0x89ABCDEF, 5000000, 0x1122334455667788)
    user_info += bytes(range(0xA0, 0xB4))
    user_info += struct.pack("<7Hh5B", 189, 75, 110, 0, 23, 0x1234, 0xABCD, -123, 130, 15, 0x7E, 0, 1)
    assert len(user_info) == 71
    user_info += b"\x02\x04Hero\x04Mate"
    user_info = struct.pack("<H", len(user_info)) + user_info[2:]
    directions = []
    for sender, iv, bootstrap, packets in [
        ("server", s2c_iv, hello, [user_info, walk, action]),
        ("client", c2s_iv, reply, [admission, walk, action]),
    ]:
        footer = b"TQServer" if sender == "server" else b"TQClient"
        # Deliberately separate packet and footer calls, retaining CFB state.
        chunks = [chunk for packet in packets for chunk in (packet, footer)]
        gameplay = encrypt(key, iv, chunks)
        assert gameplay == encrypt(key, iv, [b"".join(chunks)])
        bootstrap_wire = encrypt(b"DR654dt34trg4UI6", bytes(8), [bootstrap])
        profiles = ["user-info", "walk", "action"] if sender == "server" else ["admission", "walk", "action"]
        directions.append({"sender": sender, "ivHex": iv.hex(), "bootstrapPlainHex": bootstrap.hex(), "bootstrapWireHex": bootstrap_wire.hex(), "packetProfiles": profiles, "packetsHex": [packet.hex() for packet in packets], "gameplayWireHex": gameplay.hex()})
    return {"name": name, "explicitParameters": explicit, "primeHex": integer_hex(p), "generatorHex": integer_hex(g), "serverPrivateHex": integer_hex(server_private), "clientPrivateHex": integer_hex(client_private), "serverPublicHex": integer_hex(server_public), "clientPublicHex": integer_hex(client_public), "minimalSecretHex": minimal.hex(), "nativeKeyHex": key.hex(), "dhSize": width, "directions": directions}


def main():
    if len(sys.argv) != 3:
        raise ValueError("generate_vectors.py REPO NEW_OUTPUT.json")
    root = Path(sys.argv[1])
    output = Path(sys.argv[2])
    if hashlib.sha256((root / "assets/5065/Conquer.exe").read_bytes()).hexdigest() != CLIENT_SHA:
        raise ValueError("Native client fingerprint mismatch")
    pem = (root / "references/conquer/TQServer/GameServer/dh.pem").read_bytes()
    p, g = dh_parameters(pem)
    state = schedule(bytes(8))
    block = c.create_string_buffer(8)
    lib.BF_ecb_encrypt(c.create_string_buffer(bytes(8)), block, c.byref(state), 1)
    assert block.raw.hex() == "4ef997456198dd78"
    vectors = []
    for group, prime, generator, explicit in [("native-explicit", p, g, True), ("client-embedded", int(EMBEDDED_P, 16), 5, False)]:
        for short in [False, True]:
            vectors.append(vector(group + ("-short" if short else "-full"), prime, generator, explicit, short))
    data = {"schema": 1, "syntheticOnly": True, "fullSessionVerified": False, "oracle": "Python modular pow + OpenSSL BF_set_key/BF_cfb64_encrypt", "clientSha256": CLIENT_SHA, "nativeDhPemSha256": hashlib.sha256(pem).hexdigest(), "vectors": vectors}
    with output.open("x", encoding="utf-8", newline="\n") as stream:
        json.dump(data, stream, indent=2)
        stream.write("\n")
    print(lib.OpenSSL_version(0).decode())
    print(f"Generated {len(vectors)} public synthetic vectors: {output}")


if __name__ == "__main__":
    main()
