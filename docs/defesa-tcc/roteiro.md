# Roteiro da defesa da SHOW

Os tempos registrados são referências para ensaio e ainda não incluem os novos slides de implementação do botão, de tratadores e eventos e de execução no navegador.

## Distribuição do tempo

| Bloco | Slides | Tempo |
|---|---|---:|
| Abertura e contexto educacional | 1–7 | 04:05 |
| Desenvolvimento e exemplos | 8–28 | A revisar |
| Verificação e avaliação | 29–33 | 05:00 |
| Limitações e fechamento | 34–36 | 01:35 |

## 1. Capa

Tempo: 00:20. Acumulado: 00:00–00:20.

Apresente título, autoria e orientação. Anuncie o foco no desenvolvimento e nos resultados.

## 2. Ensino de programação e projeto de funções

Tempo: 00:45. Acumulado: 00:20–01:05.

Apresente a motivação educacional antes da ferramenta. O ensino envolve construir uma solução, não apenas conhecer a sintaxe. Use a citação indireta de Felleisen et al. (2018), já discutida na Subseção 2.1 da monografia, para explicar a relação entre representação de dados, finalidade das funções, exemplos e implementação. Relacione isso ao planejamento de uma interface: o que muda, que dados representam a aplicação e como verificar suas transformações. A frase é uma paráfrase, não uma transcrição literal do livro.

## 3. Programas interativos no ensino

Tempo: 00:40. Acumulado: 01:05–01:45.

Relacione a organização funcional de entrada e saída apresentada por Felleisen et al. (2009) aos programas interativos de estudantes. Em seguida, apresente o resultado experimental de Hundhausen e Brown (2007), agora incluído neste slide: nas condições com feedback visual da execução houve menos erros sintáticos e semânticos. O estudo não encontrou vantagem significativa da atualização automática sobre a solicitada. Isso mede desempenho nas tarefas, sem demonstrar aprendizagem de longo prazo. Relacione as interfaces da SHOW à possibilidade de observar o comportamento dos programas, sem atribuir à SHOW o efeito medido em outro ambiente. As frases são citações indiretas.

## 4. A linguagem Gleam

Tempo: 00:40. Acumulado: 01:45–02:25.

Faça a transição da motivação educacional para a linguagem empregada no trabalho. Sugestão de fala: “A SHOW foi desenvolvida em Gleam, uma linguagem funcional, estaticamente tipada e compilada. Isso significa que trabalhamos com funções e valores imutáveis, e o compilador verifica a compatibilidade dos tipos antes da execução. Os tipos próprios permitem representar as informações e alternativas do programa, que são tratadas por casamento de padrões. Esses recursos aparecem na modelagem do estado e das mensagens da SHOW. Gleam é a linguagem utilizada na disciplina de Programação Funcional da UEM, que é o contexto educacional deste trabalho. Para utilizá-la nas atividades interativas, entram os ambientes do próximo slide: o Sgleam e o SimpleCode.” Não aprofunde a sintaxe neste ponto, pois os exemplos de desenvolvimento retomam esses recursos. Base: fundamentação da monografia, seção Sistema de tipos e modelagem de dados em Gleam.

## 5. Sgleam e SimpleCode

Tempo: 00:30. Acumulado: 02:25–02:55.

Explique primeiro os dois papéis: o Sgleam reúne a infraestrutura de compilação, execução e avaliação interativa de programas em Gleam, enquanto o SimpleCode oferece o editor e o hospedeiro web. É pelo SimpleCode que o estudante escreve e executa o programa no navegador e visualiza os resultados. A SHOW amplia as possibilidades de interação dessa integração. Como comentário breve, acrescente: a SHOW também se insere nas iniciativas da UEM sobre Gleam, que incluem o ambiente de execução interativo apresentado por Pereira (2024) e o gerador inicial de código WebAssembly descrito por Wolschick (2024). Essa relação pode ser mencionada oralmente, sem ler referências no slide. Os dois ambientes já existiam antes deste trabalho. Os detalhes de QuickJS, WebAssembly e FFI ficam para os slides de desenvolvimento.

## 6. Contexto e problema

Tempo: 00:30. Acumulado: 02:55–03:25.

Comece pelo funcionamento geral, acompanhando a primeira frase: no Sgleam, o estudante constrói programas cujo resultado visual muda conforme suas ações e a passagem do tempo. Em seguida, nomeie a biblioteca responsável pelos recursos existentes, World, e relacione-a à criação de jogos e animações a partir de imagens. A terceira frase explicita a lacuna: campos de texto, botões e componentes de seleção não faziam parte dos recursos disponíveis nesse contexto. Conclua com a frase em destaque: a SHOW acrescenta esses componentes mantendo o foco em dados e funções. Faça a transição para os objetivos da biblioteca. O texto descreve o contexto anterior ao desenvolvimento da SHOW.

## 7. Objetivos e contribuições

Tempo: 00:40. Acumulado: 03:25–04:05.

Enuncie o objetivo geral e apresente brevemente as cinco frentes. As quatro primeiras resumem os objetivos específicos da monografia: API, ciclo de execução e tarefas, integração e testes, e aplicações de exemplo. A avaliação com estudantes foi acrescentada ao slide para explicitar a análise de percepção de uso realizada no trabalho. Termine destacando a contribuição para o Sgleam: ampliar seus recursos visuais e as atividades interativas com interfaces gráficas. O Sgleam e o SimpleCode já existiam. Os detalhes da implementação e das evidências serão apresentados nos próximos slides.

## 8. Da interação à atualização de estado

Tempo: 00:40. Acumulado: 04:05–04:45.

Apresente o contador como exemplo concreto dos objetivos anteriores. Acompanhe os tópicos: o modelo é um número inteiro que representa o valor atual do contador, e o estado inicial é 0. Na interação, o usuário clica em “+”. Uma mensagem representa uma ação ou acontecimento que a aplicação deve tratar; neste exemplo, Incrementar representa o pedido de aumento do contador. A função de atualização recebe o estado e a mensagem e calcula o novo valor, 1. A imagem mostra a interface após esse clique, com o valor atualizado. Os outros botões permitem decrementar ou zerar o contador. Abra com a frase em destaque, relacionando dados, mensagens e funções. Faça a transição: “Esse exemplo reúne as três partes que orientam a organização da biblioteca: o modelo, a atualização e a visualização.” A imagem ilustra o contador após um incremento, com o botão de retorno a zero identificado como Zerar.

## 9. Organização Model-View-Update

Tempo: 00:50. Acumulado: 04:45–05:35.

Percorra o diagrama com um clique de incremento. O modelo alimenta view, a interface produz uma mensagem e update calcula outro modelo.

## 10. Arquitetura da solução

Tempo: 01:15. Acumulado: 05:35–06:50.

Mostre as responsabilidades do código do estudante, da SHOW, do Sgleam e do SimpleCode. O programa executa sem acesso ao DOM. O interpretador trata as descrições de tarefas.

## 11. Componentes e composição

Tempo: 00:30. Acumulado: 06:50–07:20.

Apresente as famílias de controles e a composição por linhas e colunas. A figura demonstra dois grupos de opções independentes. Não enumere todas as funções públicas.

## 12. Representação dos componentes

Tempo: 01:05. Acumulado: 07:20–08:25.

Explique os dois tipos. Element(msg) é a estrutura comum para percorrer a interface. ButtonRepr(msg) preserva o texto, a mensagem opcional e a disponibilidade do botão. O tipo opaco mantém os detalhes encapsulados, e os módulos públicos oferecem as operações. O código à esquerda é um recorte, não o conjunto completo das variantes.

## 13. Funções públicas do botão

Tempo: 00:40. Acumulado: 08:25–09:05.

Relacione a opacidade do slide anterior às três funções públicas exibidas. new cria a representação a partir do texto; on_press associa uma mensagem ao clique; done converte ButtonRepr(msg) em Element(msg), permitindo combinar o botão com outros componentes. As operações new e on_press retornam ButtonRepr(msg). Explique que as funções delegam à implementação de element, sem exigir acesso direto aos campos pela aplicação. Faça a transição: “Agora podemos observar como essas operações são implementadas no módulo element.” Fonte: lib/sgleam/show/button.gleam.

## 14. Implementação das operações do botão

Explique como as funções do slide anterior delegam a implementação ao módulo element. new_button cria o botão com o texto recebido, nenhuma mensagem associada e habilitação verdadeira. button_done envolve a representação na variante Button, produzindo Element(msg). À direita, button_on_press usa a expansão ..repr para produzir um novo valor, mantendo os demais campos e definindo a mensagem associada ao clique. Some(message) registra a presença de uma mensagem. Relacione esse processo à imutabilidade: o valor recebido não é alterado. Essas funções também são públicas; a opacidade restringe o acesso direto à representação fora do módulo element. Transição: “Depois de entender essas operações, podemos ver como a aplicação as encadeia para construir os componentes.” Fonte: lib/sgleam/show/element.gleam.

## 15. Uma API recorrente para construir componentes

Tempo: 00:30. Acumulado: 09:05–09:35.

Retome as funções dos dois slides anteriores e mostre seu uso na aplicação. button.new cria o botão com o texto +; button.on_press associa a mensagem Incrementar ao clique; button.done produz um Element(Msg), que pode ser combinado na interface. Explique que o operador |> passa o resultado de cada etapa como primeiro argumento da próxima função. As duas primeiras etapas trabalham com ButtonRepr(Msg), e a última produz Element(Msg). O padrão de criação, configuração e finalização também aparece nos demais componentes. Faça a transição para a composição em linhas e colunas. O trecho omite imports e a definição de Msg.

## 16. Composição recursiva da interface

Tempo: 01:15. Acumulado: 09:35–10:50.

Percorra o código de dentro para fora: o botão produz Element(Msg), a linha agrupa elementos e também produz um elemento, e a coluna reúne texto e linha. Relacione essa uniformidade à composição e ao percurso recursivo de renderização.

## 17. Geração de HTML e registro de tratadores

Tempo: 01:35. Acumulado: 10:50–12:25.

Explique os dois resultados da renderização. O HTML leva um identificador e o dicionário preserva o tratador. O percurso recursivo registra componentes aninhados e escapa o texto.

## 18. Tratadores e valores dos eventos

Retome o dicionário produzido na renderização: seus valores são tratadores do tipo Handler(msg). À esquerda, Constant guarda uma mensagem já definida, como Incrementar. FromString e FromBool guardam funções que recebem, respectivamente, texto ou booleano e produzem uma mensagem da aplicação. À direita, Event representa o valor da interação recebido do hospedeiro: NoValue para uma interação sem valor adicional, StringValue para texto e BoolValue para booleano. O identificador não é uma variante de Event: ele é usado para localizar o tratador no dicionário. Por exemplo, o clique de um botão pode encaminhar o identificador registrado em data-sgleam-press e o evento NoValue; o registro recuperado é Constant(Incrementar). Transição: “Depois de localizar o tratador, precisamos combiná-lo com o evento recebido. Isso acontece na função apply.” Fonte: lib/sgleam/show/event.gleam e html.gleam.

## 19. Casamento de padrões em apply

Explique os parâmetros: apply recebe o tratador localizado e o evento recebido. Use a tabela para mostrar o casamento de padrões sobre os dois valores ao mesmo tempo. Cada linha apresenta o tratador, o evento compatível e o resultado. A letra f representa a função guardada no tratador. No primeiro caso, Constant(message) é compatível com NoValue; a função retorna a mensagem que já estava guardada. No segundo, FromString recebe StringValue e aplica a função armazenada ao texto recebido. Exemplo: FromString(NomeAlterado) e StringValue("Ana") produzem Ok(NomeAlterado("Ana")). No terceiro, o mesmo ocorre com um booleano, como a marcação de uma caixa de seleção. Ok indica que a mensagem foi produzida; Error(Nil) indica uma combinação incompatível, por exemplo, um tratador de texto recebendo um booleano. apply não atualiza o modelo: a mensagem resultante será encaminhada a update. Transição: “Agora podemos acompanhar o caminho completo de uma edição, desde o identificador no HTML até a mensagem tipada.” Fonte: lib/sgleam/show/event.gleam.

## 20. Eventos externos e mensagens tipadas

Tempo: 01:35. Acumulado: 12:25–14:00.

Acompanhe um único exemplo concreto. A renderização registra o tratador sob o identificador ilustrativo 7 e inclui a referência no HTML. A edição envia o identificador e o texto Ana. O dicionário recupera FromString(NomeAlterado), que produz NomeAlterado("Ana"). Siga as setas do fluxograma: da esquerda para a direita na linha superior e da direita para a esquerda na inferior. O fluxo mostra a representação lógica; StringValue é construído no lado Gleam a partir do conteúdo recebido, e não enviado literalmente com esse nome pelo navegador. Após o sucesso de apply, a mensagem é encaminhada a update. Explique que o nome do construtor não precisa ir ao navegador. A decodificação e a compatibilidade são verificadas antes de update.

## 21. Integração com o ambiente web

Retome o exemplo do campo de texto para distinguir as duas partes. Um Web Worker executa o programa em uma linha separada daquela que controla a página. No worker, o programa SHOW calcula o modelo, gera o HTML e transforma eventos em mensagens. Na página ficam o editor, os resultados e a captura das interações.

Explique as três funções: show_view encaminha o HTML ao ambiente para apresentação; next_event obtém o próximo evento disponível; quando não há eventos, wait_event permite aguardar uma entrada ou responder à interrupção da execução. O worker não acessa diretamente o DOM, que é a estrutura de elementos da página. Por isso, envia o HTML ao ambiente, enquanto a página captura as interações e devolve seus identificadores e valores. A SHOW usa essas informações para localizar o tratador, produzir a mensagem e encaminhá-la a update.

Transição: “Essa integração serve de base para as duas interfaces de aplicação oferecidas pela SHOW.” Fontes: lib/sgleam/system.gleam, lib/sgleam/show/internal/application.gleam e SimpleCode/src/gui_view.ts.
## 22. Duas interfaces de aplicação

Tempo: 01:35. Acumulado: 15:00–16:35.

Relacione a comparação à integração apresentada antes: ambas as interfaces usam os mesmos mecanismos de apresentação e recebimento de eventos. Acompanhe a tabela: na SimpleApp, init e update retornam apenas o modelo; na App, retornam o par formado pelo modelo e uma tarefa. A visualização produz Element(Msg) nas duas. Use o contador para exemplificar a SimpleApp e uma consulta externa para exemplificar a App. A tarefa descreve uma operação a executar; quando houver um resultado, ele volta como mensagem para a aplicação. Não apresente o adaptador interno nem os modos de execução. Termine destacando a frase do slide: as duas usam modelo, mensagens e visualização, e a diferença é a possibilidade de descrever tarefas. Faça a transição para o ciclo de execução.

## 23. Ciclo de execução da aplicação

Tempo: 01:35. Acumulado: 16:35–18:10.

Percorra o fluxograma a partir da apresentação da interface. Cada passagem considera modelo, tarefa e mensagens pendentes. Depois de view, render e show_view, acompanhe a seta até a interpretação da tarefa, cujas mensagens são acrescentadas às pendentes. A condição de parada foi omitida do diagrama para destacar o fluxo principal; mencione ao final que ela é verificada após a apresentação e permite encerrar mantendo a interface final. Se houver mensagem, o ciclo retira a próxima e a entrega a update, que calcula o novo modelo e a nova tarefa. As demais mensagens continuam pendentes. A seta de retorno à esquerda leva à apresentação do novo estado. Se não houver mensagens, o ciclo recebe ou aguarda um evento; um evento válido é convertido em mensagem e encaminhado à atualização. O diagrama resume o fluxo principal, sem detalhar modos de agrupamento de eventos. Eventos inválidos são ignorados e o encerramento solicitado pelo usuário também interrompe a espera. A tarefa não modifica diretamente o modelo: seu resultado retorna como mensagem. Fonte: lib/sgleam/show/internal/application.gleam, função loop, na implementação relatada.

## 24. Representação e composição de tarefas

Tempo: 01:45. Acumulado: 18:10–19:55.

Explique a continuação next: ela recebe sucesso ou erro e produz a próxima descrição de tarefa. No código com use, task.get não executa HTTP por si só. A continuação termina em Done com uma mensagem. Post e WakeUp seguem o mesmo desenho. then preserva as etapas futuras ao compor as descrições. Relacione tipos algébricos, funções de alta ordem e separação entre descrição e interpretação.

## 25. Interpretação de tarefas e executor simulado

Tempo: 01:20. Acumulado: 19:55–21:15.

Mostre o contrato de run_with: o interpretador recebe Task(Msg), devolve List(Msg) e não tem acesso para produzir um modelo novo. No recorte, fake.run_messages usa uma resposta exata para a URL e retorna um relatório. O adaptador usado por run_with extrai as mensagens ou trata a falha de configuração. UnexpectedRequest indica um pedido não configurado. O uso relatado na monografia é controlado e não mede rede ou espera reais. Não confundir esse recorte com a implementação web acrescentada posteriormente ao repositório.

## 26. Aplicação demonstrativa: formulário

Tempo: 00:45. Acumulado: 21:15–22:00.

Use a imagem como demonstração estática. Relacione nome, modalidade e confirmação a campos do modelo e mensagens. A inscrição permanece na sessão. Uma demonstração ao vivo, se desejada, deve usar a margem do ensaio.

## 27. Projeto de funções e verificação da lógica

Tempo: 00:55. Acumulado: 22:00–22:55.

Conecte o projeto de funções a propósito, exemplos e verificação. Percorra um incremento e o caso de zerar. As regras podem ser verificadas sem clicar. Os nomes seguem o contador da aula.

## 28. Verificação técnica

Tempo: 01:10. Acumulado: 22:55–24:05.

Apresente os 12 testes do Sgleam e os 7 do SimpleCode relatados no PDF, todos com sucesso. Dê um exemplo por camada. São resultados da versão relatada, não uma nova execução da suíte do repositório.

## 29. Avaliação com estudantes

Tempo: 01:00. Acumulado: 24:05–25:05.

Descreva o procedimento real: aula de 100 minutos, conceitos, dois exemplos, dois exercícios, discussão e questionário. Foram 16 respostas. Efeitos não foram abordados por falta de tempo. Não calcule taxa de resposta sem total de presentes.

## 30. Resultados: utilização da biblioteca

Tempo: 01:05. Acumulado: 25:05–26:10.

Explique uma vez o gráfico: cada barra soma 16, as cores representam as notas e a síntese à direita reúne 4 e 5. A facilidade de usar componentes é o ponto de atenção. Não leia todas as contagens.

## 31. Resultados: visualização das interfaces

Tempo: 00:50. Acumulado: 26:10–27:00.

Compare clareza do resultado e observação das mudanças. Destaque a visualização como percepção favorável, sem tratar o autorrelato como medida de compreensão.

## 32. Resultados: utilidade na disciplina

Tempo: 00:55. Acumulado: 27:00–27:55.

Relacione os itens ao processo de projeto de funções e ao interesse nas atividades. Registre a nota 1 sobre futuras turmas, evitando afirmar unanimidade. Não some itens em uma aprovação geral.

## 33. Limitações e continuidade

Tempo: 00:50. Acumulado: 27:55–28:45.

Agrupe as limitações. Relacione tarefas simuladas à ampliação dos interpretadores, controles limitados a novos componentes e avaliação pontual a futuras atividades.

## 34. Conclusão

Tempo: 00:45. Acumulado: 28:45–29:30.

Retome o problema inicial. A contribuição amplia atividades interativas mantendo dados e funções no centro. Termine com o potencial educativo apoiado pela implementação e pelas percepções, sem afirmar ganho de aprendizagem medido.

## 35. Obrigado

Tempo: 00:00. Acumulado: 29:30–29:30.

Encerre e abra para perguntas. Não há fala adicional planejada.

## Pontos para a arguição

- Por que não usar Elm ou Lustre diretamente? Integração com o worker do Sgleam e API de controles orientada aos conceitos da disciplina. Ver Seção 4 da monografia.
- O que o fake verifica? Descrição e composição de tarefas, retorno de mensagens e atualização do modelo, com respostas controladas. Ver Subseções 5.5, 5.6 e 6.2.
- O que os estudantes avaliaram? Componentes, interação, visualização e utilidade após uma aula, sem conteúdo de efeitos. Ver Subseção 6.3.
- O que permite concluir? Percepção predominantemente favorável no grupo respondente, sem uma medida direta de aprendizagem ou dados para explicar as notas individuais.
- O que já existia? Sgleam e SimpleCode. Ver Contribuições e Capítulo 5.

## Fontes e atribuição

- Mascote Lucy: arte oficial da linguagem Gleam, obtida em https://gleam.run/branding/ (arquivo https://gleam.run/images/lucy/lucy.svg). SVG original preservado e convertido para PNG transparente para uso no slide da linguagem.
- Conteúdo: PDF final da monografia enviado pelo autor em 25/11/2026. Páginas impressas 30–59 para implementação, 61–62 para testes, 63–65 para avaliação e 68–69 para conclusão.
- Gráficos: Tabela 3, oito itens com 16 respostas cada. Contagens em resultados.json.
- Contador: docs/aula-tcc/codigos/contador.gleam, usando os nomes do exemplo da aula.
- Figuras de interface: originais do projeto LaTeX da monografia, correspondentes às figuras do PDF final.
- Modelo: Marco A. L. Barbosa, https://github.com/malbarbo/na-progfun, CC BY-SA 4.0.

### Referências da introdução

As frases de autor e ano são citações indiretas. Os trabalhos educacionais de Felleisen e os trabalhos de Pereira e Wolschick já são discutidos na monografia. O resultado de Hundhausen e Brown (2007) foi consultado para a apresentação e se refere ao desempenho nas tarefas de seu experimento.

- FELLEISEN, Matthias; FINDLER, Robert Bruce; FLATT, Matthew; KRISHNAMURTHI, Shriram. How to Design Programs: An Introduction to Programming and Computing. 2. ed. Cambridge, Massachusetts: The MIT Press, 2018.
- FELLEISEN, Matthias; FINDLER, Robert Bruce; FLATT, Matthew; KRISHNAMURTHI, Shriram. A Functional I/O System or, Fun for Freshman Kids. ACM SIGPLAN Notices, v. 44, n. 9, p. 47–58, 2009.
- HUNDHAUSEN, Christopher D.; BROWN, Jonathan Lee. An experimental study of the impact of visual semantic feedback on novice programming. Journal of Visual Languages & Computing, v. 18, n. 6, p. 537–559, 2007. https://doi.org/10.1016/j.jvlc.2006.09.001
- PEREIRA, Rold Lorenzo Silveira. Implementação de um ambiente de execução interativo para a linguagem de programação Gleam. Maringá: Universidade Estadual de Maringá, 2024. Trabalho de Conclusão de Curso.
- WOLSCHICK, Lucas. Implementação de um gerador de código Wasm para a linguagem de programação Gleam. Maringá: Universidade Estadual de Maringá, 2024. Trabalho de Conclusão de Curso.
