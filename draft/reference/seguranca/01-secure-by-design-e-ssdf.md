# 01 — Secure by Design, SSDF, Zero Trust e proveniência

Pesquisa sobre o que é arquiteturalmente necessário para que segurança seja propriedade do default,
não uma etapa de endurecimento.

## Fontes primárias

| Fonte | O que sustenta |
|---|---|
| [CISA — Secure by Design](https://www.cisa.gov/resources-tools/resources/secure-by-design) | Diretriz conjunta de out/2023: assumir responsabilidade pelo resultado de segurança de quem usa, transparência radical e liderança explícita |
| [CISA — PDF da diretriz](https://www.cisa.gov/sites/default/files/2023-10/SecureByDesign_1025_508c.pdf) | "Secure by default": produto resiliente "de fábrica"; segurança não é opção premium; Eliminar senha padrão, reduzir guias de endurecimento, desligar recursos legados inseguros, templates e defaults seguros, alertas e divulgação |
| [NIST SP 800-218 — SSDF v1.1](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-218.pdf) | PO (preparar), PS (proteger software), PW (produzir software bem protegido), RV (responder a vulnerabilidades). PO.1.1 verifica conformidade em pontos do SDLC; PW.1.1 pede risk/threat modeling ou mapeamento de superfície; PW.9.1 exige configuração segura por default; PS.2 integridade de release; PS.3.2 proveniência; RV.3 elimina causa-raiz |
| [NIST SSDF — índice](https://csrc.nist.gov/projects/ssdf) | SSDF é baseado em resultados, não prescreve um SDLC único nem uma linguagem |
| [NIST SP 800-207 — Zero Trust](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-207.pdf) | Confiança nunca é implícita; acesso é avaliado por requisição/sessão, com o menor privilégio necessário; política dinâmica e autenticação/autorização rigorosas |
| [OWASP Threat Modeling Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html) | Quatro perguntas: o que estamos fazendo, o que pode dar errado, o que faremos, foi suficiente? STRIDE é ponto de partida técnico; mitigações viram requisitos |
| [LINDDUN GO](https://linddun.org/methods/) e [tipos de ameaça](https://linddun.org/threat-types/) | Passagem leve de privacidade: linking, identifying, non-repudiation, detecting, data disclosure, unawareness, non-compliance |
| [SLSA v1.2 — tracks](https://slsa.dev/spec/v1.2/tracks) e [provenance](https://slsa.dev/spec/v1.2/provenance) | Proveniência verificável responde onde, quando e como o artefato foi produzido; builder, processo e entradas |

## Regras arquiteturais extraídas

1. **Segurança pertence ao contrato existente.** Toda nova porta, evento, tabela ou comando
   consequente nomeia sua fronteira de confiança em `MODULE.md` ou em ADR ligado ao diff. Não se
   cria campo `security.*`.
2. **O default é seguro.** Scaffolds, receitas e exemplos não contêm senha padrão, ACL permissiva,
   debug ligado nem recurso legado inseguro. Desvio é decisão de afrouxamento com dono e ADR.
3. **Superfície pública é fechada.** Símbolo, verbo, projeção ou flag fora do manifesto é inválido e
   falha com conjunto aceito e sugestão.
4. **Crossing passa por contrato declarado.** Nenhum import direto em implementação alheia, nenhum
   SQL em tabela de outro dono.
5. **Menor privilégio por requisição**, não por pertencer ao repositório ou módulo. Identidade do
   módulo não é autoridade ambiente.
6. **Efeitos são injetados, nunca descobertos.** Relógio, id, RNG, SQL, rede e bus vivem no papel
   mundo; caso de uso recebe portas prontas.
7. **Efeito consequente é explícito e reversível.** Publicar, cobrar, mensagear, alterar permissão,
   apagar e deploy são comandos com `dry-run` e confirmação.
8. **Validar antes de I/O e falhar alto.** Input fora do schema não cai em handler padrão.
9. **Threat modeling de uma página**, ligado ao contrato que mudou: fatia, STRIDE, resposta
   (eliminar/mitigar/transferir/aceitar), teste ou ADR que carrega a decisão. LINDDUN GO entra só
   quando há dado pessoal ou dano de privacidade.
10. **Observabilidade estruturada e sem vazamento.** `stdout` é envelope; logs não carregam ator,
    token ou PII; saída grande vira `sha256` + seed/fixture.
11. **Integridade de gerado ≠ integridade de release.** `manifestsHash` e `golden` provam
    derivação/freshness; proveniência assinada e SBOM só entram quando existe pipeline real de
    release.
12. **Um único sinal de pronto:** `repo verify module=X`, com ordem fixa e erro acionável.
13. **Todo gate tem teste de remoção.** Sem sinal observável, erro que ensina e mudança de
    diff/custo ao remover, é cerimônia.
14. **Evento e trilha selados.** `schema: event/1`, `operation.id`, `order`, `trace.policy`
    versionada; divergência falha em vez de reconstruir história.

## Tradeoffs

- Threat model por módulo é teatro: congela o limite errado e vira contexto morto. Modelar só a
  mudança que cruza fronteira de confiança ou toca dado sensível.
- SBOM como inventário desconectado do build é conformidade de papel. O mecanismo útil é fixar,
  verificar e poder reverter.
- FNV-1a de manifesto não é assinatura criptográfica. Usá-la como prova de integridade adversária
  é erro conceitual.
- "Defesa em profundidade" não autoriza Nova camada de projeto: aqui ela significa várias checagens
  baratas **dentro dos artefatos já existentes**.

## Consequência para a tese

Nada disso pede terceiro pilar. Tudo isso é uma leitura de segurança de mecanismos que a tese já
possui: contrato público, papéis, portas injetadas, conjunto fechado, golden derivado, índice gerado,
ADR ligado ao diff e gate com remoção testada.
