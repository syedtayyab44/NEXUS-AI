# Local models

Model weights are not bundled in this repository. Download models through Ollama and review each model's license and hardware requirements independently.

PowerShell checks:

```powershell
ollama --version
ollama list
Invoke-RestMethod http://127.0.0.1:11434/api/tags
```

Start with a small quantized model on a lower-memory computer. The model's license is separate from this repository's Apache-2.0 source license.
