# Local models

Model weights are not bundled in this repository. Use Ollama to download models, and review each model's license and hardware requirements independently.

PowerShell checks:

```powershell
ollama --version
ollama list
Invoke-RestMethod http://127.0.0.1:11434/api/tags
```

On a lower-memory computer, start with a small quantized model. The model's license is separate from this repository's Apache-2.0 source license.
