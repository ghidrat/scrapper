<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="arte/logo-escuro.svg">
    <img src="arte/logo-claro.svg" alt="scrapper" height="56">
  </picture>
</p>

lista os membros de um servidor do discord e mostra as badges de cada conta. app de windows feito em rust, num `.exe` só.

![lista de membros com as badges de cada conta e um perfil aberto](arte/tela.png)

as contas e os servidores da imagem são inventados.

> [!WARNING]
> automatizar conta de usuário é contra as regras do discord, e a conta [pode ser encerrada](https://discord.com/safety/360044104071-tips-against-spam-and-hacking). os [termos](https://discord.com/terms) também proíbem coletar dados em massa sem autorização por escrito, com conta de usuário ou com bot. nenhum ritmo tira esse risco.

## o que faz

- lê um servidor, ou todos de uma vez, sem repetir contas
- escaneia os perfis atrás de nitro, boost e das badges que a lista não mostra
- separa em abas: com badges, nitro, boosters, glitch e bots
- filtra por badge, nome, ano da conta e conexões, e guarda os filtros que você salvar
- exporta em txt, csv ou json

**glitch** é a conta com a badge de boost e sem a de nitro. quem comprou o boost à parte aparece igual: o perfil não diz de onde ele veio.

## compilar

precisa de windows 10 ou 11, [rust](https://rustup.rs) 1.92 ou mais novo com as ferramentas do visual c++, e do [webview2](https://developer.microsoft.com/microsoft-edge/webview2/consumer/), que já vem no windows 11.

```
cargo build --release
```

sai em `target\release\scrapper.exe`. os testes rodam com `cargo test`, sem internet.

## usar

cole o token, clique em **Conectar** e escolha um servidor: os perfis já começam a ser lidos. **Ver demonstração** abre com contas inventadas e não acessa o discord.

para usar um bot, cole `Bot SEU_TOKEN` e ligue a intent `GUILD_MEMBERS` no portal do discord. bot não lê perfis.

| variável | efeito |
| --- | --- |
| `SCRAPPER_DEMO=1` | abre na demonstração |
| `SCRAPPER_DEBUG_PORT=9222` | libera o devtools nessa porta |

## limites

| ritmo | perfis |
| --- | --- |
| rápido | 50 por minuto |
| padrão | 25 por minuto |
| lento | 15 por minuto, até 240 por hora |

o discord não publica o limite. nas medições deste app ele aceitou 60 por minuto e, depois de 296 perfis em pouco mais de quatro minutos, pediu uma pausa de 1 hora. o app respeita a pausa, lembra dela mesmo fechado e volta no lento.

sem cargo de moderação, um servidor com mais de 1.000 membros pode vir incompleto: o discord esconde quem está offline, e as buscas podem não achar todos. se nenhum membro vier, o app lê as últimas 200 mensagens de cada canal, em até 5 canais, e lista quem escreveu.

## dados

o token fica só na memória e vai apenas para `discord.com` e `gateway.discord.gg`. a cada login o app pergunta a versão do cliente web a `cordapi.dolfi.es`, um serviço de terceiros, sem mandar o token. as imagens vêm de `cdn.discordapp.com`, também sem o token.

| na pasta do `.exe` | conteúdo |
| --- | --- |
| `scrapper_cache.json` | perfis lidos, valem 7 dias |
| `scrapper_limits.json` | quanto do limite cada conta já usou |
| `scrapper_state.json` | preferências e filtros salvos |
| `exports/` | listas exportadas |
| `scrapper.exe.WebView2/` | dados do webview2 |

o cache e as listas têm dados de outras pessoas. não publique.

## licença

[mit](LICENSE). as fontes usam a [sil open font license](ui/fontes/OFL.txt). o nome discord e a arte em `arte/badges` são da discord inc. e ficam fora dessas licenças. este projeto não tem ligação com o discord.
