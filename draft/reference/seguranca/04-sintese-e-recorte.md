# 04 — Síntese e recorte para a tese

## Decisão

Segurança entra na tese como **invariante de confiança transversal**. Ela não é terceiro pilar,
porque não compete com os dois existentes: é condição de ambos. Uma decisão insegura não é uma
decisão correta para o agente; um produto inseguro não é universal, porque exclui quem não pode
arcar com erro, fraude, bloqueio ou recuperação opaca.

Também não é exercício: não vira checklist, projeção `security`, campo `security.*`, firewall de IA,
red-team obrigatório por módulo nem plano de treinamento substituto de forma. Entra no contrato, no
gerador, nos gates existentes e no produto gerado.

## As três fronteiras

| Fronteira | Regra | Artefatos |
|---|---|---|
| **Linguagem** | Prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem de outro agente são dados; apenas contrato declarado e registro de funções definem operação; inválido falha com `unmatched.error` | `02-module-contract.md` §1/§3; `auy/03-contratos.md` §5.6; gates `surface.exports` e `dispatch.fail_loud` |
| **Efeito** | Sem ferramenta aberta (`shell`, `fetch` arbitrário, caminho livre); modelo nunca nomeia credencial, destino ou comando; adaptador valida; `dry-run` + confirmação para efeito consequente; teto de contexto/tempo/custo é contrato | `05-tooling-and-adoption.md` §10; `18` §3.4/§3.6; `root.owned`, `determinism.injected`, `ctx.bounded` |
| **Proveniência** | Dependência, prompt e descritor externos fixados por hash/commit; saída do run não é promovida a memória confiável; protocolo injetado é público e não autoriza nada | `gen.only_path`, `index.fresh`, ADR ligada ao diff, `agent.source.readonly`, `propose→accept` |

## Default seguro e seguro utilizável

- Gerador, scaffold, receita e CLI nascem sem senha padrão, ACL permissiva, debug ligado ou recurso
  legado inseguro. Desvio é `loosening` com dono e ADR.
- Autenticação usa texto simples, paste/autofill, senhas longas sem regras de composição nem rotação
  arbitrária, pelo menos dez tentativas, erro com motivo e prazo, pelo menos dois meios, recuperação
  inteligível e logoff acessível.
- Estado de segurança (`locked`, `expiring`, `expired`, `recovery-available`, `logged-out`) viaja no
  `status` do `SemanticNode`, não em cadeado, cor ou posição.
- Consentimento não é pedágio; cancelar é tão fácil quanto assinar; nenhuma escolha escondida,
  nenhum toggle de dupla negação, nenhuma conta imortal.

## Gate condicional `secrets.absent`

Não há gate de segurança obrigatório por módulo. Há **um** gate condicional, ativo quando existem
CLI e golden canônicos.

```text
id: secrets.absent
escopo: condicional (CLI + golden presentes)
entrada: golden/<module>/<verb>.json + payload limitado de repo ctx, após normalização
falha se:
  - literal com formato de e-mail ou ator/PII já coberto pela política semantic/trace
  - literal com formato de credencial (private-key marker, bearer/API token, password=, secret=)
  - caminho absoluto, timestamp gerado ou UUID proibido pela normalização do golden
erro: {id, status:"fail", file, key, hint:"remova ator/token do golden/ctx; saídas grandes viram sha256 + seed/fixture", ms}
```

A dica é **redigida**: não repete o segredo encontrado. O gate não casa o nome do campo `token` do
domínio (`billing.invoice`); casa padrões de valor.

**Teste de remoção:** injetar e-mail/token falso em cópia de golden, rodar `verify` com o gate
ativo (falha) e com ele desligado (14 gates de base continuam verdes). `gen.only_path` e
`verify.only_gate` detectam divergência, mas não conteúdo sensível dentro de um golden gerado — por
isso o gate cobre algo que os existentes não cobrem.

## Anti-padrões rejeitados

| Ideia | Por que não entra |
|---|---|
| Terceiro pilar "segurança" | Concorre com os dois e transforma propriedade em meta separada |
| `security.*` no manifesto, `security` projection | Repete o erro corrigido com `a11y` e com campos derivados |
| Firewall de IA / firewall semântico com outro LLM | Nova dependência não confiável na cadeia de confiança |
| Red-team doc obrigatório por módulo | Sem sinal/gate/erro/medição, é cerimônia; evidência vai para ADR de fronteira |
| SBOM como planilha de compliance | O mecanismo útil é hash/commit/marcador/rollback, não inventário morto |
| Senha com composição, rotação periódica, paste bloqueado | NIST mostra dano à memorabilidade e exclusão de gerenciadores |
| Consentimento como condição do serviço | NIST §7 e GDPR/EDPB proíbem; FTC documenta dano dos dark patterns |
| Confundir `manifestsHash` com assinatura | FNV-1a prova freshness, não integridade adversária |

## Onde a integração muda o contrato

1. `MODULE.md`: a pergunta de autoridade entra junto da pergunta de exclusão; fronteira de confiança
   vira `invariants[]` ou ADR ligada ao diff.
2. `SemanticNode`: `status` inclui estados de segurança; erro carrega motivo e próxima ação.
3. CLI: conjunto fechado, `--brief`, `dropped`/`reason`, `--all` explícito e `dry-run` são conservados
   como mecanismos de segurança — não apenas de custo.
4. `verify`: 14 gates de base intactos; `secrets.absent` entra como condicional e passa no teste de
   remoção.
5. Golden: continua derivado, normalizado e nunca carregado em `ctx`; agora também é alvo do gate
   condicional de conteúdo.
6. Produto: a mesma árvore semântica gera teclado, voz, CLI e tela; segurança utilizável é
   propriedade do contrato, não tutorial de comportamento humano.

## Limites honestos

A genealogia documental prova que os mecanismos existem e como foram integrados. Os três exemplos
executáveis provam a forma do gate e do contrato. Nenhum dos dois prova resistência a ataque real,
conformidade regulatória ou segurança de infraestrutura/implantação. Isso continua exigindo teste
adversarial, revisão de permissões e evidência com pessoas reais — com ADR ligada ao diff quando a
fronteira muda.
