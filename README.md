<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="arte/logo-escuro.svg">
    <img src="arte/logo-claro.svg" alt="scrapper" height="56">
  </picture>
</p>

app de windows que lista os membros de um servidor do discord e mostra as badges de cada um. é um `.exe` só, feito em rust.

![lista de membros com as badges de cada conta e um perfil aberto, na demonstração](arte/tela.png)

> [!WARNING]
> isso é contra as [regras do discord](https://discord.com/terms) e você [pode perder a conta](https://discord.com/safety/360044104071-tips-against-spam-and-hacking), mesmo indo devagar.

## o que faz

- lê um servidor ou todos de uma vez, sem repetir conta
- escaneia os perfis atrás de nitro, boost e das badges que só aparecem lá
- abas pra nitro, boosters, glitch, bots e quem tem badge
- filtro por badge, nome, ano da conta e conexões
- exporta em txt, csv ou json

**glitch** é conta com boost bugado, a badge de boost aparece mas a de nitro não. quem só comprou boost também cai nessa aba.

## compilar

não tem `.exe` pronto aqui, então vai ter que compilar. precisa de windows 10 ou 11, [webview2](https://developer.microsoft.com/microsoft-edge/webview2/consumer/) (no 11 já vem) e [rust](https://rustup.rs) 1.92 pra cima com as ferramentas do visual c++.

```
cargo build --release
```

o `.exe` sai em `target\release\scrapper.exe`.

## usar

cole seu token, clique em **Conectar** e escolha um servidor, que o escaneamento começa sozinho. o token fica só na memória e só vai pro discord.

se quiser só ver como é, clique em **Ver demonstração**. é tudo conta inventada.

token de bot também serve, só não lê perfil. cole `Bot SEU_TOKEN` e ligue a intent `GUILD_MEMBERS` no portal do discord.

## limites

no começo o scrapper escaneava rápido demais e dava rate limit, aí coloquei três ritmos:

| ritmo | perfis |
| --- | --- |
| rápido | 50 por minuto |
| padrão | 25 por minuto |
| lento | 15 por minuto, no máximo 240 por hora |

o limite certo eu não sei, o discord não publica. num teste ele aceitou 60 por minuto, mas depois de 296 perfis mandou esperar 1 hora. quando isso acontece o scrapper espera, e pode até fechar que ele lembra. depois volta no lento.

em servidor com mais de 1.000 membros pode faltar bastante gente se você não for moderador, porque o discord esconde quem está offline.

## dados

tudo que o scrapper salva fica na pasta do `.exe`. não passe essa pasta pra ninguém, ali tem dados de outras pessoas e o id da sua conta.

no login ele também consulta a versão do cliente web no `cordapi.dolfi.es`, que não é meu nem do discord.

## licença

o código é [mit](LICENSE). as badges são do discord, que não tem nada a ver com isso aqui.
