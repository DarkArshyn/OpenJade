"""Export bounded original Prince clips, including their authored root channels.

This diagnostic does not emulate native transition mixing or execute instruction tracks.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import numpy as np
from prince_resources import Resources
from prince_animation import Skeleton, decode_tracks


def export(actor, output, sources, action=16):
    if output.exists():
        raise ValueError("Output already exists")
    data = actor.read_bytes()
    if data[:8] != b"OJACT001":
        raise ValueError("Unsupported actor")
    nb, nt, nv, rate, duration = struct.unpack_from("<3I2f", data, 8)
    resources = Resources(sources)
    skeleton = Skeleton(resources)
    bones = b"".join(struct.pack("<i16f", parent, *matrix.ravel())
                     for parent, (matrix, _, _) in zip(skeleton.parents, skeleton.nodes))
    if nb != 62 or data[28:28+len(bones)] != bones:
        raise ValueError("Actor skeleton differs from source")
    at = 28+len(bones)
    for _ in range(nt):
        _, _, count = struct.unpack_from("<3I", data, at)
        at += 12+20*count
        if at > len(data):
            raise ValueError("Truncated actor")
    if action not in (1, 4, 16, 17):
        raise ValueError("Unsupported action")
    descriptor_key = struct.unpack_from("<I", resources.get(0x2D000ACC), action*4)[0]
    descriptor = resources.get(descriptor_key)
    clip_key = struct.unpack_from("<I", descriptor, 2)[0]
    rate = struct.unpack_from("<f", descriptor, 34)[0]
    clip = resources.get(clip_key)
    opaque = b""
    if action == 4:
        # Bounded observation, NOT a generic instruction-track decoder.
        if clip_key != 0x2D000AD2 or len(clip) != 3454 or struct.unpack_from("<HHII", clip, 3282) != (0x4013, 65535, 136, 0):
            raise ValueError("Unrecognized locomotion instruction track")
        if struct.unpack_from("<HH", clip) != (39, 2):
            raise ValueError("Unexpected locomotion track count")
        opaque = clip[3282:]
        tracks = decode_tracks(struct.pack("<H", 38) + clip[2:3282])
    else:
        tracks = decode_tracks(clip)
    duration = max(t["duration_ticks"] for t in tracks)
    if (rate, duration) != {1:(5,20),4:(15,10),16:(12,6),17:(15,11)}[action]:
        raise ValueError("Unexpected source timing")
    result = bytearray(b"OJACT001")+struct.pack("<3I2f", nb+1,len(tracks),nv,rate,float(duration))
    for parent,(matrix,_,_) in zip(skeleton.parents,skeleton.nodes):
        result += struct.pack("<i16f",nb if parent < 0 else parent,*matrix.ravel())
    result += struct.pack("<i16f",-1,*np.eye(4).ravel())
    for track in tracks:
        rotation = track["kind"] == "rotation"
        target = nb if track["target"] == 65535 else track["target"]
        result += struct.pack("<3I",target,0 if rotation else 1,len(track["keys"]))
        for key in track["keys"]:
            value = np.asarray(key["values"],float)/(32768 if rotation else 1)
            if not rotation:
                value = np.r_[value,0.]
            result += struct.pack("<5f",key["tick"],*value)
    result += data[at:]
    output.write_bytes(result)
    return dict(action=action, descriptor=f"{descriptor_key:08X}", clip=f"{clip_key:08X}",rate=rate,duration=duration,
                opaque_instruction_track_hex=opaque.hex(),
                source_sha256=hashlib.sha256(clip).hexdigest(),
                sha256=hashlib.sha256(result).hexdigest(),
                limitation="Authored root displacement; no native blend, collision or locomotion parity")

if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("actor",type=Path);p.add_argument("output",type=Path)
    p.add_argument("--sources",nargs="+",type=Path,required=True)
    p.add_argument("--action",type=int,choices=(1,4,16,17),default=16)
    a=p.parse_args();print(json.dumps(export(a.actor,a.output,a.sources,a.action),indent=2))
