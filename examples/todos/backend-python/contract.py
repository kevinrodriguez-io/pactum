import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "generated"))
import todos_contract as contract

Endpoint = contract.Endpoint
FORMAT = contract.HostFormat.JSON
