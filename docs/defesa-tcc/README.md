# Defesa do TCC: SHOW

Apresentação de Matheus Cenerini Jacomini, orientado por Marco Aurélio Lopes Barbosa, na UEM.

São **34 slides**, incluindo capa e encerramento. Os tempos do roteiro ainda não incluem os novos slides de implementação do botão, de tratadores e eventos e de execução no navegador. O foco é a implementação, com representação de componentes, composição recursiva, registro de tratadores, conversão de eventos, ciclo de execução e interpretação de tarefas, além da verificação técnica e dos resultados com estudantes. A introdução contextualiza o ensino de programação com Felleisen et al. (2018, 2009) e Hundhausen e Brown (2007), e apresenta a linguagem Gleam e os papéis do Sgleam e do SimpleCode. A relação com os trabalhos de Pereira (2024) e Wolschick (2024) fica como comentário de fala no roteiro. As referências completas e as orientações de fala ficam reunidas no roteiro.

## Arquivos e edição

- **slides.pdf**: apresentação para projetar.
- **slides.md**: fonte principal em Markdown. Cada título de nível 2 inicia um slide. Edite este arquivo para alterar o conteúdo.
- **metadata-defesa.yml**: título, autoria e instituição.
- **roteiro.md**: orientação de fala, tempos e pontos para a arguição.
- **fig/*.tikz**: diagramas e gráficos editáveis em LaTeX.
- **fig/*.pdf**: figuras de interfaces da monografia.
- **resultados.json**: contagens da Tabela 3.
- **gerar-graficos.py**: regenera os gráficos a partir do JSON, com a biblioteca padrão do Python.
- **slides.tex**: gerado pelo Pandoc. Alterações diretas serão sobrescritas ao regenerar.
- **estilo.tex**, **titulos.tex** e **template/**: mesmo modelo Beamer/Metropolis, fontes e sintaxe Gleam da aula prática.

## Gerar no Ubuntu/WSL

A partir da raiz do repositório:

~~~sh
bash docs/defesa-tcc/gerar-slides.sh
~~~

O script usa Pandoc e Tectonic no PATH ou as ferramentas já existentes em docs/aula-tcc/.tools/bin. Não baixa executáveis. O Tectonic pode baixar fontes e pacotes LaTeX no primeiro uso.

Para alterar os gráficos, edite o JSON e execute:

~~~sh
cd docs/defesa-tcc
python3 gerar-graficos.py
bash gerar-slides.sh
~~~

Também é possível editar diretamente o TikZ. A geração pelo Python sobrescreve os três gráficos de resultados.

## Gerar no PowerShell

Com Pandoc e Tectonic instalados:

~~~powershell
./docs/defesa-tcc/gerar-slides.ps1
~~~

Os parâmetros -Pandoc e -Tectonic aceitam caminhos completos. Para atualizar os gráficos, execute python docs/defesa-tcc/gerar-graficos.py antes.

## Conteúdo e escopo

A fonte de conteúdo é o PDF final da monografia fornecido pelo autor. Os slides mantêm o escopo relatado no trabalho, incluindo tarefas com executor simulado e a aula de avaliação sem conteúdo de efeitos. Alterações posteriores do runtime não entram automaticamente na apresentação.

Os gráficos preservam as distribuições dos oito itens, sem calcular uma aprovação geral. Os três grupos ficam separados para facilitar a leitura.

O formulário aparece como figura estática para permitir a apresentação sem rede ou troca de aplicativo. Uma demonstração ao vivo é opcional e deve caber na margem do ensaio.

## Licença e atribuição

Template e identidade visual adaptados das notas de Programação Funcional de Marco A. L. Barbosa, https://github.com/malbarbo/na-progfun, sob CC BY-SA 4.0. A apresentação mantém essa licença. Conteúdo da defesa de Matheus Cenerini Jacomini.

Mascote Lucy no slide de Gleam: arte oficial de https://gleam.run/branding/. O SVG original e o PNG transparente utilizado na apresentação estão na pasta fig.
