# Bugfix Requirements Document

## Introduction

La aplicación Claw no utiliza correctamente la configuración de Ollama local cuando está especificada en el archivo `.env`. Cuando un usuario configura `OLLAMA_BASE_URL` y especifica un modelo con formato Ollama (como `gemma4:26b`), la aplicación intenta conectarse incorrectamente a las APIs de Google en lugar del servidor Ollama local configurado.

Este bug impide que los usuarios utilicen modelos locales de Ollama, forzándolos a depender de APIs externas incluso cuando tienen configurado explícitamente un servidor local.

## Bug Analysis

### Current Behavior (Defect)

1.1 WHEN el usuario configura `CLAUDE_MODEL="gemma4:26b"` (formato Ollama con `:`) y `OLLAMA_BASE_URL="http://localhost:18789/v1"` en `.env` THEN el sistema intenta conectarse a `https://generativelanguage.googleapis.com/v1beta/openai/chat/completions` (Google API) en lugar del servidor Ollama local

1.2 WHEN el usuario configura un modelo con formato `model:tag` (característico de Ollama) y tiene `OLLAMA_BASE_URL` configurado THEN el sistema ignora la configuración de `OLLAMA_BASE_URL` y usa la URL por defecto del proveedor detectado incorrectamente

1.3 WHEN el modelo comienza con "gemma" (como `gemma4:26b`) THEN el sistema lo detecta como un modelo de Google en lugar de Ollama, a pesar de tener el formato `model:tag` característico de Ollama

### Expected Behavior (Correct)

2.1 WHEN el usuario configura `CLAUDE_MODEL="gemma4:26b"` (formato Ollama con `:`) y `OLLAMA_BASE_URL="http://localhost:18789/v1"` en `.env` THEN el sistema SHALL conectarse a `http://localhost:18789/v1/chat/completions` (servidor Ollama local configurado)

2.2 WHEN el usuario configura un modelo con formato `model:tag` (característico de Ollama) THEN el sistema SHALL detectar el modelo como Ollama independientemente del prefijo del nombre del modelo

2.3 WHEN el modelo tiene formato `model:tag` THEN el sistema SHALL priorizar la detección de Ollama sobre cualquier otra detección basada en prefijos de nombre

2.4 WHEN `OLLAMA_BASE_URL` está configurado en `.env` y el modelo es detectado como Ollama THEN el sistema SHALL usar el valor de `OLLAMA_BASE_URL` en lugar de la URL por defecto

### Unchanged Behavior (Regression Prevention)

3.1 WHEN el usuario configura un modelo de Google sin formato Ollama (como `gemini-flash`, `gemini-pro`) THEN el sistema SHALL CONTINUE TO conectarse a la API de Google usando `GOOGLE_BASE_URL` o su valor por defecto

3.2 WHEN el usuario configura modelos de otros proveedores (Claude, xAI, OpenAI) THEN el sistema SHALL CONTINUE TO detectar y conectarse correctamente a sus respectivas APIs

3.3 WHEN el usuario configura modelos de Ollama con prefijos comunes (como `llama3.2:7b`, `qwen2.5-coder:7b`, `deepseek-r1:7b`) THEN el sistema SHALL CONTINUE TO detectarlos correctamente como modelos de Ollama

3.4 WHEN no hay `OLLAMA_BASE_URL` configurado y se usa un modelo de Ollama THEN el sistema SHALL CONTINUE TO usar la URL por defecto de Ollama (`http://localhost:11434/v1`)
