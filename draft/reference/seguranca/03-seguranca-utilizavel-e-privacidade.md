# 03 — Segurança utilizável, privacidade e universalidade

## Fontes primárias

| Fonte | O que sustenta |
|---|---|
| [NIST SP 800-63B-4 §8 — Customer Experience](https://pages.nist.gov/800-63-4/sp800-63b/customer/) | Usabilidade no nexo entre efetividade, eficiência, satisfação, acessibilidade e opcionalidade; texto simples, legibilidade,≥10 tentativas, feedback de erro e de throttling, aviso antes de timeout, logoff acessível, autofill/paste, alternativas de autenticador, populações excluídas |
| [§3 — Authenticators](https://pages.nist.gov/800-63-4/sp800-63b/authenticators/) | Mínimo 15 caracteres (8 em MFA), máximo ≥64, Unicode e espaço, sem regras de composição, sem rotação arbitrária, blocklist com motivo, sem KBA, paste/autofill permitidos, OOB sem e-mail e sem aprovação cega |
| [§4 — Events](https://pages.nist.gov/800-63-4/sp800-63b/events/) | Pelo menos dois meios de autenticação, binding com notificação independente, quatro classes de recuperação, códigos com validade e expiração explicada |
| [§5 — Session](https://pages.nist.gov/800-63-4/sp800-63b/session/) | Logoff acessível e sempre disponível, cookie seguro sem PII, aviso prévio de inatividade |
| [§7 — Privacy](https://pages.nist.gov/800-63-4/sp800-63b/privacy/) | Avaliar retenção por probabilidade e impacto; previsibilidade e gerenciabilidade; consentimento não pode condicionar o serviço |
| [Apêndice A — Passwords](https://pages.nist.gov/800-63-4/sp800-63b/passwords/) | Composição tem ganho menor que o percebido e dano severo à memorabilidade; bloquear espaço/símbolo é precaução desnecessária com hashing correto |
| [GDPR Art. 25](https://eur-lex.europa.eu/eli/reg/2016/679/art_25/oj/eng) | Medidas no momento de definir os meios e durante o tratamento; minimização por default em quantidade, extensão, prazo e acessibilidade |
| [EDPB Guidelines 4/2019 v2.0](https://www.edpb.europa.eu/system/files/documents/files/file1/edpb_guidelines_201904_dataprotection_by_design_and_by_default_v2.0_en.pdf) | Clareza, linguagem simples, semântica, acessibilidade, contextualidade, **universal design**, multicanal; retirar consentimento tão fácil quanto dar |
| [Cavoukian — 7 princípios](https://www.sfu.ca/~palys/Cavoukian-2011-PrivacyByDesign-7FoundationalPrinciples.pdf) | Pró-ativo, default, embutido, soma positiva entre privacidade e segurança, ciclo de vida, visibilidade, centrado na pessoa |
| [Whitten & Tygar — Why Johnny Can't Encrypt](https://www.usenix.org/legacy/events/sec99/full_papers/whitten/whitten_html/) | 12 participantes, maioria não conseguiu assinar+criptografar em 90 min; falta de feedback do estado de segurança, termos inconsistentes, default inseguro |
| [FTC — Dark Patterns Report 2022](https://www.ftc.gov/system/files/ftc_gov/pdf/P214800%20Dark%20Patterns%20Report%209.14.2022%20-%20FINAL.pdf) | Crenças falsas, informação oculta, cobrança não autorizada, cancelar mais difícil que assinar, sludge, promíncia assimétrica, toggle de dupla negação, contas imortais |

## Design rules

- **Linguagem:** instruções, prompts, notificações e erros em linguagem simples; sigla expandida;
  alto contraste; fonte que distingue `O` de `0`; não usar ícone de cadeado/escudo que imite
  indicador do navegador; alvo de toque maior em telas pequenas.
- **Entrada:** permitir mostrar texto digitado; tempo suficiente para OTP (≥1 min, idealmente 2);
  pelo menos 10 tentativas; erro diz o que aconteceu, tentativas restantes e prazo da próxima.
- **Senha:** aceitar autofill e paste; ≥64 caracteres aceitos, incentivar frases longas com espaço;
  nenhuma regra de composição; nenhuma rotação arbitrária; blocklist com motivo; sem pergunta secreta;
  nunca truncar; salvar com salt+hash adequado.
- **Recuperação:** pelo menos dois meios; notificação independente no binding; códigos com validade
  curta; expiração explica a causa; biometria nunca é fator único e tem alternativa para luvas,
  luz, lesão ou cirurgia; SMS não é único canal (área rural).
- **Sessão:** avisar cerca de dois minutos antes do timeout; pedir para salvar trabalho; ajuda
  self-service; logoff acessível sempre disponível.
- **Privacidade:** retenção avaliada por probabilidade **e** impacto; consentimento recusável sem
  perder o serviço; minimização e pseudonimização desde a concepção dos meios de tratamento.
- **Feedback do estado:** bloqueado, expirando, expirado, recuperação disponível e sessão encerrada
  precisam ser nomeados e anunciados — nunca só cadeado, cor ou posição.

## O que a tese já tem para receber isso

| Regra | Artefato AIOA |
|---|---|
| Erro acionável e legível, com motivo da rejeição | `SemanticNode` + `{code,message,reproduce,hint?,retryable?}` |
| Estado de segurança viajando com a superfície | `status` do `SemanticNode`, mesmo evento que atualiza `visual`/`voice`/`cli` |
| Minimização por default e pseudonimização | `semantic` PII-free; hash de ator sob política selada; golden sem ator |
| Alternativas e recuperação acessível | Pergunta de exclusão por camada + `operations` registradas |
| Paste/autofill, senha longa, sem composição/rotação | `MODULE.md` → "Como mudar"/"Não fazer"; regra pura + teste colocalizado |
| Consentimento não condicional e simetria de escolha | Decisão com ADR ligada ao diff, população afetada, alternativas descartadas |

## Anti-padrões

1. Complexidade decorativa de senha: `A-z0-9!`, rotação a cada 90 dias, proibição de espaço/Unicode.
2. Bloquear paste/autofill, máscara absoluta ou `autocomplete="off"`: retira o gerenciador de senhas
   que a própria segurança recomenda.
3. Consentimento como pedágio, "Aceite para continuar", Reject cinza, toggle de dupla negação,
   escolha escondida em cinco abas, cancelar mais difícil que assinar.
4. Corrigir com ARIA ou com "modo acessível" paralelo: o defeito é semântica decidida tarde.
5. Erro opaco, timeout sem aviso, tentativas esgotadas sem prazo, nenhum logoff, chave privada
   apagada sem aviso de irreversibilidade.

## Síntese para a tese

Privacidade e segurança são soma positiva, não troca. Um controle que depende de vigilância humana
constante exclui quem está sob carga cognitiva, usando leitor de tela, com mobilidade reduzida, em
dispositivo antigo ou com baixa literacia digital. A pergunta de exclusão se aplica ao fluxo de
autenticação sem metáfora: se a resposta não alterou o `SemanticNode` nem as `operations`, ela ainda
não virou arquitetura.
