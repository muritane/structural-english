# Speaking and audio production

Status: planned, no configured executable endpoint.

Potential reuse: [Piper](https://github.com/OHF-Voice/piper1-gpl) for local text-to-speech or an existing OS/cloud speech API; choose against actual assessment needs and review licensing. A TTS adapter should accept text and voice/language settings and return an audio artifact with format, sample rate and provenance. Do not equate synthetic pronunciation with successful oral interaction.

The current HTTP client expects JSON. Binary audio delivery, playback, recording, and audio artifact storage must be added or supplied through an explicit JSON artifact contract before this capability is available in the workbench. No software installation is required yet.
