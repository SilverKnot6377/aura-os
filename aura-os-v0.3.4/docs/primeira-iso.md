# Primeira ISO do Aura OS — guia visual 🖼️

> **A ideia em 1 frase:** o GitHub gera a ISO pra você na nuvem (grátis),
> seu PC fraco só baixa e testa. Sem VM pesada pra compilar nada.

```
Você sobe o código  →  GitHub gera a ISO  →  você baixa  →  testa
     (5 min)            (20–45 min, nuvem)     (~2 GB)      (VM leve ou pen)
```

---

## Passo 1 — Criar o repositório no GitHub (2 min)

1. Entra em **github.com** → botão **+** (canto superior direito) → **New repository**
2. **Repository name:** `aura-os`
3. Marca **Public** ✅
   - Por quê? Em repo público, o GitHub Actions é **grátis e ilimitado**.
   - Em repo privado, cada build consome minutos da sua quota mensal
     (Free = 2.000 min/mês) e o armazenamento da ISO conta na quota.
   - Nada de segredo vai nesse repo: é só código do sistema. Senhas e
     chaves **nunca** entram aqui.
4. **Não** marca "Add a README" (o projeto já tem o dele)
5. Clica **Create repository**

## Passo 2 — Subir a pasta `aura-os` (3 min)

Na página do repo novo e vazio, clica em **uploading an existing file**
e arrasta **o conteúdo** da pasta `aura-os` (não a pasta em si):

```
aura-os/
├── .github/     ← o robô que gera a ISO (não esquece esta!)
├── docs/
├── linux/
├── rust/
└── README.md
```

> ⚠️ A pasta `.github` começa com ponto e pode estar escondida no
> explorador de arquivos. Se ela não subir, a aba Actions fica vazia.
> Confere no repo se `.github/workflows/build-iso.yml` existe.

Clica **Commit changes** no final da página. Pronto, código no ar.

## Passo 3 — Disparar a geração da ISO (1 clique + espera)

1. No repo, aba **Actions** (topo)
2. Na esquerda: **Aura OS — Build ISO**
3. Botão **Run workflow** → **Run workflow** de novo pra confirmar
4. Vai tomar um café ☕ — leva **~20 a 45 minutos**
   - Bolinha amarela = gerando · ✅ verde = ISO pronta · ❌ vermelho = erro
   - Se der vermelho, clica na execução, abre o passo que falhou e
     manda print pro Jarvis. Não precisa tentar adivinhar o erro.

## Passo 4 — Baixar a ISO

1. Clica na execução ✅ verde
2. Rola até **Artifacts** → **aura-os-iso** → baixa o `.zip`
3. Descompacta: dentro tem a **ISO** (~1,5–2,5 GB) e um arquivo
   `aura-os-iso.sha256.txt` (a "impressão digital" pra conferir que
   o download veio inteiro)

> ⏰ O artifact fica guardado só **7 dias**. Baixou, tá seu pra sempre.

## Passo 5 — Testar sem machucar seu PC

### Opção A — VM leve (recomendada primeiro)

Seu PC é modesto, então configurações mínimas e honestas:

| Programa | Peso | Configuração sugerida |
|---|---|---|
| **VirtualBox** (grátis) | leve | 2 GB RAM · 2 núcleos · disco virtual 20 GB |
| **QEMU** (grátis, via terminal) | o mais leve | comando abaixo |

```bash
qemu-system-x86_64 -m 2048 -enable-kvm -cdrom aura-os-0.1-amd64.hybrid.iso
```

- 2 GB de RAM chegam porque o desktop é XFCE, feito pra ser leve.
- Se o PC engasgar, fecha o navegador durante o teste. 😄
- Usuário da sessão live: **`aura`** (sem senha). É só pra experimentar,
  não vira seu sistema principal.

### Opção B — Pen drive bootável (teste no hardware real)

1. Pen drive de **8 GB ou mais** — ⚠️ **tudo que está nele será apagado**.
   Faz backup antes, sem exceção.
2. Grava a ISO com **balenaEtcher** ou **Rufus** (grátis, 3 cliques:
   escolher ISO → escolher pen → gravar).
3. Reinicia o PC e escolhe boot pelo pen (geralmente F12, F8 ou Esc
   ao ligar — varia por fabricante).
4. Testa **sem instalar**: o modo live não toca no seu disco.
   Só instala quando você mandar, um dia, com calma.

## Passo 6 — O que fotografar e mandar pro Jarvis 📸

Três prints e a gente sabe exatamente onde estamos:

1. **Boot** — a tela inicial com a logo Aura aparecendo?
2. **Login** — chegou na tela de entrada (LightDM)?
3. **Desktop** — área de trabalho aberta, com wallpaper e painel?

Se travar em alguma tela, foto dela também — erro fotografado é
erro meio resolvido.

---

## Limites honestos (pra ninguém se surpreender)

- **Custo:** R$ 0 em repo público. Em privado, consome quota de minutos
  e armazenamento — por isso o guia manda público.
- **Tempo de build:** ~20–45 min na nuvem (limite do GitHub: 6 h/job).
- **Tamanho:** ISO estimada em ~1,5–2,5 GB; download vem em `.zip`.
- **Validade do download:** artifact guardado por 7 dias no GitHub.
- **Estado real:** esta é a **primeira** ISO (v0.1) — serve pra provar
  que arranca até o desktop. Tema refinado, intro Plymouth animada e
  instalador com branding Aura vêm nas iterações seguintes, comparando
  com o protótipo v0.2 que você já aprovou.
