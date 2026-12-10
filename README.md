# MX Unleashed — Android

MX Unleashed (PS2) rodando nativo no Android, com o motor openMX (GPL-3.0).

## Como funciona

- Instale o APK.
- Na primeira abertura, o app baixa os dados do jogo por dentro do próprio
  app. Você não precisa fornecer nenhum arquivo nem copiar nada manualmente.
- Depois disso, é só jogar. As atualizações do jogo e dos dados também chegam
  por dentro do app.

## Requisitos

- Android 8 ou mais recente, 64-bit (arm64).
- Espaço livre suficiente para os dados do jogo (o app informa o tamanho
  antes de baixar).
- Controle Bluetooth ou os botões de toque na tela.

## Sobre os dados

Os dados do jogo são extraídos do disco original (versão americana,
SLUS-20767) e distribuídos como um pacote de dados separado do APK. O código
do motor é o openMX, licenciado sob GPL-3.0.

## Estado atual

O jogo está em Free Ride: escolha uma pista e uma moto e ande à vontade.
Carreira, corridas contra adversários (Supercross/Nationals) e outros
veículos pilotáveis ainda não estão no motor openMX — o que existe hoje é o
Free Ride, com tela dividida e multijogador local/online em andamento no
projeto original.

## O motor

O motor é o [openMX](https://github.com/FIZL0/openmx), de FIZL0,
licenciado sob GPL-3.0 — este repositório é um fork dele, adaptado para
Android com download dos dados dentro do app. A licença está em
[`LICENSE`](LICENSE) e o README original do projeto está guardado em
[`docs/upstream-README.md`](docs/upstream-README.md) como referência.

## Construindo o APK

Pré-requisitos: JDK 17+, Android SDK (platform `android-36`, build-tools,
NDK r28) e Rust com o target `aarch64-linux-android`:

```sh
rustup target add aarch64-linux-android
tools/apk.sh
```

O APK sai em `dist/mx-unleashed.apk`. O script assina com o keystore de
release do projeto quando ele está configurado (veja `tools/apk.sh`); sem
ele, assina com o keystore de debug, só para desenvolvimento. Os testes
do motor rodam com `cargo test -p game-render -p game-sim`.

## Dados do jogo (pacote `mx-data-v1`)

O pacote de dados (`data/`, com `manifest.json` e o marcador `.complete`) é
baixado pelo app na primeira abertura e verificado por SHA256, arquivo por
arquivo. O formato do pacote e do manifesto está documentado em
[`crates/openmx/src/data.rs`](crates/openmx/src/data.rs); os arquivos do
jogo nunca entram neste repositório.
