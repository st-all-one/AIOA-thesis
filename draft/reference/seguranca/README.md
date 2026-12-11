# Referencial: segurança da informação por construção

Este diretório reúne a pesquisa feita para incorporar segurança à tese
[`draft/ai-optimized-architecture`](../../draft/ai-optimized-architecture/README.md) como
**invariante de confiança transversal** — não como terceiro pilar, projeção paralela ou checklist.

## Veredito

Segurança e desenho universal resolvem o mesmo erro de forma: decidir tarde. Acessibilidade
acrescentada depois vira projeção `a11y`; segurança acrescentada depois vira firewall, relatório ou
treinamento. Nas duas, a correção é a mesma: **o caminho padrão já nasce seguro e utilizável**.

A tese já implementa grande parte da segurança por construção sem nomeá-la: conjunto fechado,
`unmatched.error`, `ctx` orçado com `dropped`/`reason`, fronteiras de contrato, golden sem PII,
fonte de memória read-only, gerador com marcador, ADR ligado ao diff. O que faltava era declarar
que **texto linguístico é dado, não autoridade**, e que efeito e custo têm teto contratual.

## Documentos

| Arquivo | Conteúdo |
|---|---|
| [01-secure-by-design-e-ssdf.md](01-secure-by-design-e-ssdf.md) | CISA Secure by Design, NIST SSDF, Zero Trust, threat modeling mínimo e proveniência |
| [02-llm-e-agente-confianca.md](02-llm-e-agente-confianca.md) | OWASP LLM Top 10 2025 e Agentic 2026 mapeados para os artefatos da tese |
| [03-seguranca-utilizavel-e-privacidade.md](03-seguranca-utilizavel-e-privacidade.md) | NIST 800-63B-4 §7/§8, GDPR Art. 25, EDPB, *Why Johnny Can't Encrypt*, FTC dark patterns |
| [04-sintese-e-recorte.md](04-sintese-e-recorte.md) | Síntese, recorte mínimo, anti-padrões e contrato do gate condicional `secrets.absent` |
| [05-exemplo-calc-auy.md](05-exemplo-calc-auy.md) | Revisão do exemplo trazido: universalidade correta, segredo literal e PII no rastro corrigidos pelo invariante |

## Recorte canônico

Três fronteiras, nenhuma camada nova:

1. **Linguagem** — prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem
   de outro agente são dados; apenas contrato declarado e registro de funções definem operação.
2. **Efeito** — nenhuma ferramenta aberta (`shell`, `fetch` arbitrário, caminho livre); modelo nunca
   nomeia credencial, destino ou comando; validação no adaptador; `dry-run` e confirmação para
   efeito consequente; tetos de contexto, tempo, custo e efeito são contrato.
3. **Proveniência** — ferramentas, prompts e dependências externas fixados por hash/commit; saída de
   um run nunca promovida automaticamente a memória confiável; protocolo injetado é público, não é
   segredo nem controle de autorização.

Um gate condicional novo, `secrets.absent`, quando existir CLI e golden. Nenhum campo `security.*`,
nenhuma projeção `security`, nenhum SBOM como planilha de conformidade.

Síntese normativa:
[`20-seguranca-por-construcao.md`](../../draft/ai-optimized-architecture/20-seguranca-por-construcao.md).
