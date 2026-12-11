# Glossário operacional do referencial

Este glossário fixa o sentido dos termos usados nas sínteses e no exemplo completo. Quando um autor
usa um termo com sentido diferente, a síntese correspondente registra a divergência.

| Termo | Sentido adotado aqui | Não confundir com |
|---|---|---|
| **Domínio** | Problema de negócio e suas regras, independentemente de tecnologia | Camada de persistência ou conjunto de classes ORM |
| **Modelo de domínio** | Estrutura conceitual que captura regras e linguagem do domínio | Diagrama de classes completo do sistema |
| **Linguagem ubíqua** | Vocabulário compartilhado entre especialistas e implementação, com o mesmo token em código, teste e documento | Lista de sinônimos informais |
| **Bounded context** | Fronteira explícita onde um modelo se aplica e tem meaning próprio | Módulo técnico arbitrário |
| **Agregado** | Unidade de consistência com uma raiz que protege invariantes | Classe grande ou transação de banco |
| **Value object** | Valor imutável sem identidade, comparável por conteúdo | DTO mutável |
| **Entidade** | Objeto com identidade contínua ao longo do tempo | Registro de tabela |
| **Invariante** | Regra que deve valer antes e depois de toda transição válida | Validação de formulário |
| **Evento de domínio** | Fato passado, imutável, nomeado na linguagem do domínio | Comando (intenção de mudar o estado) |
| **Comando** | Intenção de executar uma mudança; pode ser rejeitada | Evento (já aconteceu) |
| **Porta** | Contrato na fronteira do núcleo, moldado pelo que o núcleo precisa | Interface genérica criada “para o futuro” |
| **Adaptador** | Implementação concreta que traduz uma tecnologia externa para uma porta | Camada de serviços com lógica de negócio |
| **Composition root** | Único ponto que monta o grafo de dependências | Service locator espalhado |
| **Pureza** | Ausência de efeitos observáveis além do retorno; mesma entrada, mesma saída | Código sem classes |
| **Referential transparency** | Possibilidade de substituir uma expressão pelo seu valor sem alterar o programa | Apenas “sem `mut`” |
| **Efeito** | Qualquer interação com mundo externo: I/O, tempo, aleatoriedade, rede, mutação observável | Qualquer chamada de função |
| **CQRS** | Separação entre modelos de escrita e leitura; não exige bancos diferentes | Simplesmente ter DTO de leitura |
| **Event sourcing** | Estado derivado de sequência append-only de eventos | Armazenar logs de auditoria ao lado do estado |
| **Projeção** | Modelo de leitura materializado a partir de eventos | Consulta SQL qualquer |
| **Monólito modular** | Um deploy, fronteiras internas explícitas e verificáveis | Monólito sem fronteiras |
| **Acoplamento** | Grau em que uma mudança em A exige mudança em B | Dependência de tipos apenas |
| **Coesão** | Grau em que elementos de uma unidade pertencem juntos | Número de arquivos na pasta |
| **Raio de explosão** | Extensão do impacto de uma mudança | Complexidade ciclomática |
| **Costura (seam)** | Ponto onde o comportamento pode ser substituído sem editar o chamador | Qualquer `if` de configuração |
| **Inversão de dependência** | Módulos de alto nível não dependem de detalhes de baixo nível; ambos dependem de abstrações | Injeção de dependência por framework |

## Frases de decisão derivadas

- Use **comando** quando a operação pode falhar; use **evento** para descrever o que já ocorreu.
- Crie **porta** quando houver troca real, teste determinístico ou política externa; não crie para
  “arquitetura bonita”.
- Prefira **invariante nomeada e testada** a agregado por convenção.
- Prefira **fronteira verificável** a convenção oral.
- Em dúvida entre abstração e duplicação pequena, escolha duplicação até que a segunda mudança
  mostre o eixo real de variação.
