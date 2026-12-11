# 02 — LLM, agentes e confiança

## Fontes primárias

| Fonte | O que sustenta |
|---|---|
| [OWASP Top 10 for LLMs 2025](https://owasp.org/www-project-top-10-for-large-language-model-applications/assets/PDF/OWASP-Top-10-for-LLMs-v2025.pdf) e [índice](https://genai.owasp.org/llm-top-10/) | Definições e mitigações de LLM01–LLM10 |
| [LLM01 — Prompt Injection](https://genai.owasp.org/llmrisk/llm01-prompt-injection/) | Injeção direta e indireta; não há prevenção infalível; segregar conteúdo externo, menor privilégio, tratar saída como não confiável |
| [LLM02 — Sensitive Information Disclosure](https://genai.owasp.org/llmrisk/llm022025-sensitive-information-disclosure/) | PII e segredos vazam por prompt, contexto e saída; redaction, controle de acesso e separação de dados |
| [LLM03 — Supply Chain](https://genai.owasp.org/llmrisk/llm032025-supply-chain/) | Proveniência de modelo, dados, dependências e ferramentas; hashing e verificação |
| [LLM05 — Improper Output Handling](https://genai.owasp.org/llmrisk/llm052025-improper-output-handling/) | Saída do modelo é entrada não confiável: encoding, parameterização, validação de schema |
| [LLM06 — Excessive Agency](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/) | Minimizar funções, permissões e autonomia; executar no contexto do usuário; aprovação humana para impacto alto; complete mediation no sistema de destino |
| [LLM07 — System Prompt Leakage](https://genai.owasp.org/llmrisk/llm072025-system-prompt-leakage/) | Prompt não deve ser tratado como segredo nem usado como controle de autorização |
| [LLM10 — Unbounded Consumption](https://genai.owasp.org/llmrisk/llm102025-unbounded-consumption/) | Limites de entrada, cotas, timeout, throttling e sandbox |
| [OWASP Agentic Applications 2026](https://genai.owasp.org/top-10-for-agentic-applications-2026) e [guia PDF](https://genai.owasp.org/wp-content/uploads/2026/11/OWASP-Top-10-for-Agentic-Applications-2026-12.6-1-1.pdf) | ASI01–ASI10: desvio de objetivo, abuso de ferramenta/permissão, cadeia de suprimentos do agente, memória/contexto envenenado, comunicação entre agentes e confiança humana |
| [ASI04 — Agentic supply chain](https://genai.owasp.org/agentic-applications-2026/asi04-agentic-supply-chain-vulnerabilities/) | Descritores de ferramentas/MCP e composição em runtime podem ser envenenados; fixar e ter kill switch |

## Conclusão central

As duas listas convergem para a mesma tese: **não confiar em linguagem gerada como autoridade**.
O controle deve estar em código determinístico fora do modelo, com contexto e efeitos limitados e
proveniência de cada dependência.

## Risco → mecanismo AIOA

| Risco | Mitigação arquitetural | Mecanismo AIOA | Situação |
|---|---|---|---|
| Injeção direta/indireta, desvio de objetivo | Texto recuperado é dado; instruções fora do caminho de efeito; validação determinística de formato; menor privilégio | `closed.sets`, `unmatched.error`, `read_first` orçado, `scope.required`, contrato público | Implícito; falta dizer explicitamente que descritor de ferramenta e mensagem de par não são autoridade |
| Divulgação de dado sensível, abuso de permissão | Redação antes de qualquer projeção; acesso por tarefa; nunca segredo no prompt | `trace.pii_boundary`, `semantic` PII-free, hash de ator sob política selada | Já forte; falta cobrir texto arbitrário recuperado, não só campo de ator |
| Cadeia de suprimentos | Fixar dependência, prompt e descritor por hash/commit; rejeitar divergência; rollback | `gen.only_path`, marcador `@generated`, golden `sha256`, ADR no diff | Implícito para artefatos próprios; falta wording para externos |
| Output handling / ferramenta insegura | Nunca passar texto gerado para shell, `eval`, SQL, caminho ou URL; validar no adaptador; allowlist de egress | registro de funções, `edge.declared`, `errors.structured`, `determinism.injected` | Implícito para despacho interno; falta dizer que modelo nunca nomeia caminho/credencial |
| Agência excessiva | Minimizar ferramentas/funções/permissões; sem ferramenta aberta; aprovação para impacto alto; mediação no destino | `operations`, `ports.budget`, `adr.linked`, composition root, `dry-run` + confirmação | Quase todo implícito; falta regra explícita de "nenhuma ferramenta aberta" |
| Vazamento do prompt de sistema | Não colocar credencial, papel ou decisão de autorização no prompt; assumir que ele será lido | `protocol.static`, golden nunca em `ctx`, gates fora do modelo | Parcial; falta frase canônica: protocolo é público |
| Memória/contexto envenenado | Particionar por permissão; validar origem; não reingerir própria saída como verdade | `agent.source.readonly`, `derived.not_stored`, `edges.explicit`, `propose→accept` | Implícito; falta proibição explícita de auto-promoção |
| Consumo ilimitado | Teto de token, custo, tempo e ações; quota; timeout; sandbox | `ctx.bounded`, `--brief`, `handoff.budgeted`, `scope.required`, clock injetado | Implícito; falta declarar teto como contrato, não humor de sessão |

## O que rejeitar

- **Camada de "firewall de IA"** como novo componente: adiciona dependência não confiável e terceiro
  pilar disfarçado.
- **Projeção `security`** ao lado de `semantic|json|summary|trace`: mesmo erro da projeção `a11y`.
- **Documento obrigatório de red-teaming por módulo**: sem sinal, gate, erro e medição é cerimônia.
  Achados de adversarial test entram como evidência na ADR que mudou a fronteira.
- **SBOM/AIBOM como planilha de compliance**: fique com o mecanismo (hash, commit, marcador, rollback).
- **"Manter o prompt secreto" como controle**: OWASP diz o contrário — prompt não contém segredo e
  não autoriza nada.
- **Outro LLM como "firewall semântico"**: reproduz o mesmo problema de injeção na cadeia de confiança.

## Três frases que precisavam existir

1. Nenhum texto linguisticamente rico — prompt, documento recuperado, descritor de ferramenta, saída
   de modelo ou mensagem de outro agente — é autoridade: apenas o papel de contrato e o registro de
   funções definem operações.
2. Nenhuma ferramenta aberta. O modelo nunca nomeia caminho, shell, URL de destino ou credencial;
   o adaptador valida antes do efeito.
3. O protocolo injetado é público. Não esconde segredo, não decide permissão e não é fronteira de
   segurança.
