"""pytest configuration — adds the Python SDK to sys.path so tests can import pearity."""
import sys
from pathlib import Path

# Add sdks/python to sys.path so `import pearity` works without pip install
SDK_DIR = Path(__file__).parent.parent / "sdks" / "python"
if str(SDK_DIR) not in sys.path:
    sys.path.insert(0, str(SDK_DIR))
