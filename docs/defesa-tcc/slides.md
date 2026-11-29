## Ensino de programação e projeto de funções

Aprender a programar envolve **analisar problemas, representar informações e organizar soluções**.

Felleisen et al. (2018) propõem um projeto sistemático que relaciona a representação dos dados, o propósito das funções, os exemplos e a construção gradual do programa.

- Identificar os dados que representam o problema.
- Especificar funções e elaborar exemplos.
- Implementar, verificar e revisar a solução.

## Programas interativos no ensino

Felleisen et al. (2009) apresentam uma infraestrutura para que os estudantes possam construir programas interativos utilizando programação funcional.

Hundhausen e Brown (2007) observaram menos erros sintáticos e semânticos nas condições com feedback visual da execução, em comparação à condição sem feedback.

**Proposta da SHOW:** oferecer um contexto interativo, por meio de intefaces gráficas, para aplicar conceitos de programação funcional e observar seus resultados no aprendizado.

## A linguagem Gleam

Gleam é uma linguagem de programação **funcional, estaticamente tipada e compilada**.

::: {.columns}
:::: {.column width="76%"}
- **Funções e imutabilidade:** organizar transformações que produzem novos valores.
- **Tipagem estática:** verificar a compatibilidade dos tipos durante a compilação.
- **Tipos próprios e casamento de padrões:** representar informações e tratar as alternativas do programa.
::::
:::: {.column width="20%"}
\includegraphics[width=\linewidth]{fig/gleam-lucy.png}
::::
:::

**Gleam é a linguagem utilizada na disciplina de Programação Funcional da UEM.**

## Sgleam e SimpleCode

A SHOW está integrada a dois repositórios existentes.

**Sgleam** (Student Gleam)

- Ambiente voltado ao ensino de programação funcional com Gleam.
- Integra compilação, execução, verificação e construção de programas interativos.

**SimpleCode**

- Editor web que integra o Sgleam.
- Permite escrever e executar programas no navegador e apresentar seus resultados.

## Contexto e problema

No Sgleam, programas interativos apresentam resultados visuais que mudam em resposta às ações do usuário e à passagem do tempo.

Essa interação é oferecida pela biblioteca **World** (\texttt{sgleam/world}), utilizada para criar **jogos e animações** a partir de imagens.

Os recursos disponíveis não incluíam a construção de interfaces gráficas para aplicações web, utilizando componentes como campos de texto, botões e seleções.

**A SHOW foi desenvolvida para incorporar esses componentes ao Sgleam, mantendo o foco nos conceitos de programação funcional.**

## Objetivos

**Projetar, implementar e verificar a experiência com a SHOW.**

- **API e componentes:** definir a construção e composição de interfaces.
- **Execução e tarefas:** implementar aplicações com tarefas descritas como dados.
- **Integração e testes:** integrar ao Sgleam e ao SimpleCode e verificar interfaces e eventos.
- **Exemplos:** demonstrar componentes, aplicações e consultas externas.
- **Avaliação com estudantes:** analisar a percepção de uso da biblioteca na disciplina.

## Exemplo: Contador

**Na SHOW, a interação é organizada por meio de dados, mensagens e funções.**

::: {.columns}
:::: {.column width="59%"}
- **Modelo:** um número inteiro representa o valor atual do contador.
- **Estado inicial:** o contador começa em 0.
- **Interação:** o usuário clica no botão “+”.
- **Mensagem:** representa uma ação ou acontecimento que a aplicação deve tratar.
- **Atualização:** uma função recebe o estado e a mensagem e calcula o novo estado: 0 → 1.
- **Visualização:** a interface apresenta o valor atualizado.
::::
:::: {.column width="37%"}
\vspace*{0.7cm}
\begin{center}
\includegraphics[width=0.6\linewidth]{fig/contador.png}

\small Após um clique em “+”.
\end{center}
::::
:::

## Arquitetura Model-View-Update

\begin{center}
\input{fig/mvu.tikz}
\end{center}

O modelo é um valor imutável. A atualização calcula um novo valor.

## Arquitetura da solução

\begin{center}
\input{fig/arquitetura.tikz}
\end{center}

A SHOW organiza componentes, mensagens e tarefas. O SimpleCode apresenta a interface e encaminha as interações.

## Componentes e composição

::: {.columns}
:::: {.column width="55%"}
**Apresentação e entrada**

Texto, botão, campo de texto, área de texto e link.

\vspace{0.35cm}

**Seleção**

Caixa de seleção, grupo de opções e lista de seleção.

\vspace{0.35cm}

**Organização**

Linhas e colunas podem conter outros componentes.
::::
:::: {.column width="41%"}
\includegraphics[height=4.4cm]{fig/opcoes.pdf}
::::
:::

## Representação dos componentes

Recortes da representação interna:

::: {.columns}
:::: {.column width="48%"}
~~~gleam
pub type Element(msg) {
  Text(TextRepr)
  Button(ButtonRepr(msg))
  Row(LayoutRepr(msg))
  Column(LayoutRepr(msg))
  // Outras variantes omitidas
}
~~~
::::
:::: {.column width="48%"}
~~~gleam
pub opaque type ButtonRepr(msg) {
  ButtonRepr(
    label: String,
    on_press: Option(msg),
    enabled: Bool,
  )
}
~~~
::::
:::

\texttt{msg} relaciona os componentes às mensagens da aplicação.

As representações opacas permitem configurar valores pela API pública.

## Funções públicas do botão

\begingroup
\fvset{fontsize=\small}

O módulo \texttt{button} oferece funções para criar e configurar a representação opaca.

::: {.columns}
:::: {.column width="48%"}
~~~gleam
pub fn new(label: String) -> ButtonRepr(msg) {
  element.new_button(label)
}
pub fn on_press(
  button: ButtonRepr(msg),
  message: msg,
) -> ButtonRepr(msg) {
  element.button_on_press(
    button, message,
  )
}
~~~

\texttt{new} cria o botão; \texttt{on\_press} associa uma mensagem ao clique.
::::
:::: {.column width="48%"}
\vspace*{2.15cm}

~~~gleam
pub fn done(button: ButtonRepr(msg))
  -> Element(msg) {
  element.button_done(button)
}
~~~

\texttt{done} produz um elemento da interface.
::::
:::

\endgroup

## Implementação interna do botão

\begingroup
\fvset{fontsize=\small}

::: {.columns}
:::: {.column width="48%"}
~~~gleam
pub fn new_button(label: String)
  -> ButtonRepr(msg) {
  ButtonRepr(
    label: label,
    on_press: None,
    enabled: True,
  )
}
pub fn button_done(
  repr: ButtonRepr(msg),
) -> Element(msg) {
  Button(repr)
}
~~~
::::
:::: {.column width="48%"}
\vspace*{1.55cm}

~~~gleam
pub fn button_on_press(
  repr: ButtonRepr(msg),
  message: msg,
) -> ButtonRepr(msg) {
  ButtonRepr(..repr,
    on_press: Some(message))
}
~~~
::::
:::

No módulo \texttt{element}, \texttt{..repr} mantém os demais campos e produz um novo valor.

\endgroup

## Uma API recorrente para construir componentes

~~~gleam
button.new("+")
  |> button.on_press(Incrementar)
  |> button.done
~~~

1. Criar o componente.
2. Configurar suas propriedades e interações.
3. Produzir um \texttt{Element(Msg)} para compor a interface.

O operador \texttt{|>} passa o resultado de cada etapa como primeiro argumento da próxima função.

## Composição recursiva da interface

~~~gleam
layout.column([
  text.new(model.nome) |> text.done,
  layout.row([
    button.new("Confirmar")
      |> button.on_press(Confirmar)
      |> button.done,
  ]) |> layout.done,
]) |> layout.done
~~~

Linhas e colunas recebem listas de \texttt{Element(Msg)}.

Um agrupamento também produz um elemento, permitindo aninhar a composição.

## Geração de HTML e registro de tratadores

\begin{center}
\input{fig/renderizacao.tikz}
\end{center}

- Percurso recursivo da árvore de componentes.
- Identificador no HTML associado ao tratador no dicionário.

## Tratadores e valores dos eventos

\begingroup
\fvset{fontsize=\small}

::: {.columns}
:::: {.column width="53%"}
**O tratador permanece no programa.**

~~~gleam
pub opaque type Handler(msg) {
  Constant(msg)
  FromString(fn(String) -> msg)
  FromBool(fn(Bool) -> msg)
}
~~~

Guarda uma mensagem pronta ou uma função que produz a mensagem.

Exemplo: \texttt{Constant(Incrementar)}.
::::
:::: {.column width="43%"}
**O evento representa o valor recebido.**

~~~gleam
pub type Event {
  NoValue
  StringValue(String)
  BoolValue(Bool)
}
~~~

Representa uma interação sem valor adicional, com texto ou com booleano.

Exemplo: um clique produz \texttt{NoValue}.
::::
:::

\vspace{\baselineskip}

O identificador recebido permite localizar o\newline
\texttt{Handler(msg)} no dicionário.

\endgroup

## Casamento de padrões em apply

A função \texttt{apply} combina o tratador localizado com o evento recebido.

\begingroup
\small

| Tratador | Evento recebido | Resultado |
|---|---|---|
| \texttt{Constant(mensagem)} | \texttt{NoValue} | \texttt{Ok(mensagem)} |
| \texttt{FromString(f)} | \texttt{StringValue(texto)} | \texttt{Ok(f(texto))} |
| \texttt{FromBool(f)} | \texttt{BoolValue(valor)} | \texttt{Ok(f(valor))} |
| Qualquer outra combinação | | \texttt{Error(Nil)} |

\endgroup

\texttt{f} é a função guardada no tratador para produzir a mensagem.

**Exemplo do botão:** \texttt{Constant(Incrementar)} com \texttt{NoValue} produz \texttt{Ok(Incrementar)}.

A mensagem produzida será encaminhada à função de atualização.

## Fluxo de tratamento do campo de texto.

Exemplo: editar um campo de nome.

\begin{center}
\resizebox{0.98\linewidth}{!}{\input{fig/fluxo-input.tikz}}
\end{center}

O navegador transporta o identificador e o valor. O tratador permanece no programa.

Entradas malformadas, identificadores desconhecidos e tipos incompatíveis são descartados.

## Integração com o ambiente web

Um **Web Worker** executa código em uma linha de execução separada daquela que controla a página.

::: {.columns}
:::: {.column width="48%"}
**No worker: programa SHOW**

- Executar a lógica e gerar o HTML.
- \texttt{show\_view}: enviar o HTML ao ambiente.
- \texttt{next\_event}: obter o próximo evento disponível.
- \texttt{wait\_event}: aguardar uma entrada ou interrupção.
::::
:::: {.column width="48%"}
**Na página: interface do SimpleCode**

- Receber o HTML.
- Apresentar o editor e os resultados.
- Atualizar os elementos visíveis.
- Capturar as interações e encaminhar identificadores e valores ao worker.
::::
:::

O worker não acessa diretamente o **DOM**, a estrutura de elementos da página. A página recebe o HTML e devolve os identificadores e valores das interações.

## Duas interfaces de aplicação

| Função | \texttt{SimpleApp} | \texttt{App} |
|---|---|---|
| \texttt{init} | \texttt{Model} | \texttt{\#(Model, Task(Msg))} |
| \texttt{update} | \texttt{Model} | \texttt{\#(Model, Task(Msg))} |
| \texttt{view} | \texttt{Element(Msg)} | \texttt{Element(Msg)} |

**SimpleApp:** trabalha apenas com o estado. Exemplo: um contador que atualiza o valor a cada clique.

**App:** permite retornar o estado e uma tarefa. Exemplo: solicitar uma consulta externa e tratar a resposta como mensagem.

As duas utilizam modelo, mensagens e visualização; a diferença está na possibilidade de descrever tarefas.

## Ciclo de execução da aplicação

Cada passagem considera o **modelo**, a **tarefa** e as **mensagens pendentes**.

\begin{center}
\resizebox{0.91\linewidth}{!}{\input{fig/ciclo-aplicacao.tikz}}
\end{center}

O ciclo também pode encerrar por uma **condição de parada**, mantendo a apresentação final.

## Representação e composição de tarefas

Uma tarefa guarda a operação e o que fazer com seu resultado.

Recorte do tipo \texttt{Task(a)}:

~~~gleam
Get(
  url: String,
  next: fn(Result(String, HttpError)) -> Task(a),
)
~~~

A continuação pode produzir a mensagem que volta à aplicação:

~~~gleam
fn consultar(url: String) -> Task(Msg) {
  use resultado <- task.get(url)
  task.done(ConsultaConcluida(resultado))
}
~~~

\texttt{Post} e \texttt{WakeUp} seguem a mesma organização. \texttt{then} encadeia tarefas.

## Interpretação de tarefas e executor simulado

A função \texttt{run\_with} recebe um interpretador com o contrato:

~~~gleam
execute: fn(Task(Msg)) -> List(Msg)
~~~

Nos exemplos e testes, o executor simulado procura respostas configuradas:

~~~gleam
fake.run_messages(consultar(url), [
  fake.GetResponse(url, Ok("Conteúdo predefinido")),
])
~~~

## Verificação técnica

| Ambiente | Testes relatados | Cobertura |
|---|---:|---|
| Sgleam | 12 | Aplicações, opções, tarefas, CLI e WebAssembly |
| SimpleCode | 7 | Integração ponta a ponta no worker web |

**Todos os testes passaram nos cenários elaborados.**

- Apresentação inicial, atualização e encerramento.
- Conversão de eventos e independência dos grupos de opções.
- Ordem das mensagens e composição de tarefas com respostas controladas.

## Avaliação com estudantes

**Aula prática de 1h40**, incluindo o questionário, na disciplina de Programação Funcional da UEM.

1. Apresentação dos conceitos e da biblioteca com dois exemplos.
2. Dois exercícios, com tempo para resolução e discussão das soluções.
3. Questionário individual ao final: **16 respostas**.

Oito afirmações, de 1 (discordo totalmente) a 5 (concordo totalmente).

**Efeitos e tarefas não foram abordados por falta de tempo.**

## Resultados: utilização da biblioteca

\begin{center}
\input{fig/resultados-utilizacao.tikz}
\end{center}

A facilidade de uso dos componentes reuniu a menor proporção de concordância: **11 de 16** respostas com nota 4 ou 5, com mediana **4**.

## Resultados: visualização das interfaces

\begin{center}
\input{fig/resultados-visualizacao.tikz}
\end{center}

Predomínio de concordância quanto à clareza do resultado e à observação das mudanças na interface.

## Resultados: utilidade na disciplina

\begin{center}
\input{fig/resultados-utilidade.tikz}
\end{center}

As respostas sugerem aceitação da proposta. O interesse em futuras turmas **não foi unânime**.

## Limitações e continuidade

::: {.columns}
:::: {.column width="48%"}
**Escopo atual**

- Componentes e estilos limitados.
- Sem roteamento ou persistência próprios.
- Implementação restrita ao ambiente web e executadas no navegador por meio do SimpleCode
- Avaliação em uma aula com 16 alunos, sem abordar efeitos.
::::
:::: {.column width="48%"}
**Trabalhos futuros**

- Explorar um hospedeiro desktop.
- Ampliar componentes e opções visuais.
- Investigar em maior escala a acessibilidade, desempenho e uso em novas atividades.
::::
:::

## Conclusão

A SHOW amplia as atividades interativas possíveis no Sgleam com componentes para entrada de dados, seleção de opções e apresentação de informações.

A API mantém o estado, as mensagens e as funções no centro da construção da aplicação, permitindo relacionar o desenvolvimento de interfaces aos conceitos de programação funcional estudados na disciplina.

A avaliação com os alunos indicou uma recepção predominantemente favorável à proposta, com interesse em utilizar a biblioteca em atividades da disciplina.

Embora os resultados estejam restritos ao grupo e à oficina realizada, a implementação e a avaliação oferecem uma base para aperfeiçoar a SHOW e continuar investigando o uso de interfaces gráficas no ensino de programação funcional.

## Obrigado

**Muito obrigado!**

Aluno: Matheus Cenerini Jacomini.

Orientador: Marco Aurélio Lopes Barbosa.

Código: \url{https://github.com/Mathayuz/sgleam}
