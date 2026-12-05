"""Compare every result and initialized byte with Rust arrayvec 0.7.8."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent

def compare(rlib, kamotsu):
    with tempfile.TemporaryDirectory() as temporary:
        reference = Path(temporary) / "rust-arrayvec"
        subprocess.run(["rustc", "--edition=2024", HERE / "reference.rs", "-L", f"dependency={rlib.parent}",
                        "--extern", f"arrayvec={rlib}", "-o", reference], check=True)
        records = subprocess.check_output([reference])
    subprocess.run([kamotsu, "--package", HERE, "build"], check=True)
    out = subprocess.check_output([HERE / "target/debug/arrayvec_compare"], input=records, env={**os.environ,"PATH":""})
    assert out == b"2002\n", out
    print("2,002 operations at seven capacities matched every returned value and initialized byte.")

if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--rlib",required=True,type=lambda p:Path(p).resolve(strict=True))
    cli.add_argument("--kamotsu",required=True,type=lambda p:Path(p).resolve(strict=True))
    args=cli.parse_args()
    compare(args.rlib,args.kamotsu)
