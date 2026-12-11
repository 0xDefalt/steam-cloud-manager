# Defalt's Steam Cloud Manager

Aplicativo desktop em Rust para listar, baixar e excluir arquivos da Steam Cloud por AppID. Esta versão é para Windows de 64 bits.

O aplicativo abre em inglês por padrão. No menu lateral, abra **Settings** e escolha **English** ou **Português (Brasil)**. Em **Theme**, escolha **Light** para Catppuccin Latte ou **Dark** para Catppuccin Mocha. As escolhas são salvas para a próxima abertura.

## Como usar

1. Abra a Steam, entre na sua conta e deixe a sincronização do jogo terminar. Feche o jogo antes de gerenciar os arquivos.
2. Na tela **Home** (**Início**), informe o AppID do jogo e clique em **Connect** (**Conectar**). Você encontra o número na URL do jogo na loja Steam, logo após `/app/`.
3. Use **Refresh** (**Atualizar**) para recarregar a lista. Marque um arquivo e clique em **Download file** (**Baixar arquivo**) para salvar uma cópia local.
4. Para excluir, marque um ou mais arquivos e confirme em **Delete files** (**Excluir arquivos**). A Steam remove a cópia local e propaga a exclusão durante a sincronização. Use **Disconnect** (**Desconectar**) ao terminar e confira a sincronização no cliente Steam.

O aplicativo usa a sessão Steam já aberta no Windows. A lista contém os arquivos que o jogo expõe pela interface `ISteamRemoteStorage`. Saves que o jogo sincroniza apenas pelo Steam Auto-Cloud podem ficar fora da lista. Esses arquivos podem ser consultados na [página de armazenamento da conta Steam](https://store.steampowered.com/account/remotestorage).

## Compilar

Use Rust estável para Windows x64. Com o alvo padrão `x86_64-pc-windows-msvc`, instale as ferramentas C++ do Visual Studio e o Windows SDK.

```powershell
cargo run --locked
cargo test --locked
cargo build --release --locked
```

O executável gerado é `target\release\defalts-steam-cloud-manager.exe`. Ao executá-lo diretamente, mantenha `steam_api64.dll` ao lado dele. O Cargo encontra essa biblioteca durante `cargo run`. Para localizar a DLL preparada pelo `steamworks-sys`, execute `Get-ChildItem target\release\build -Recurse -Filter steam_api64.dll`.

## Releases para Windows

O workflow [Windows installers](.github/workflows/windows-release.yml) roda a cada push na `main`. Ele testa o aplicativo e gera dois instaladores Windows x64 com WiX, um `.msi` e um `-Setup.exe` que contém o mesmo MSI. Ambos incluem `steam_api64.dll` e criam um atalho no menu Iniciar. Os instaladores são para todos os usuários do computador e usam as permissões de instalação do Windows.

A versão vem de `Cargo.toml` e deve estar refletida em `Cargo.lock`. A primeira publicação será `v1.0.0`. Para publicar outra, aumente a versão e envie a mudança para a `main`. Pushes com a mesma versão ainda produzem os instaladores na aba **Actions**. O workflow preserva os arquivos de uma release já publicada.

Os instaladores gerados pelo workflow são distribuídos sem assinatura digital.

## Referências

- [Steam Cloud File Manager Lite de GMMan](https://github.com/GMMan/SteamCloudFileManagerLite), referência para o fluxo de conexão, listagem, download e exclusão.
- [Documentação da Steam Cloud](https://partner.steamgames.com/doc/features/cloud) e [API ISteamRemoteStorage](https://partner.steamgames.com/doc/api/ISteamRemoteStorage).
- [Carbon Design System](https://carbondesignsystem.com/) e [paleta Catppuccin](https://catppuccin.com/palette/), aplicados aos controles nativos em Rust.
- [IBM Plex Sans](https://github.com/IBM/plex), distribuída sob a SIL Open Font License. O arquivo `IBM-Plex-OFL.txt` acompanha o ZIP e o código-fonte em `assets/fonts/`.
