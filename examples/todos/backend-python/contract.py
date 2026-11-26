import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "generated"))
import todos_contract as contract

FORMAT = contract.HostFormat.JSON
