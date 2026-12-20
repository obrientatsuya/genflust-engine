# ADR 0016 — Recursos de arte fora do v1 (fase 11)

**Status:** estudo concluído em 2026-12-19; **exclusão mantida** (ENG-11-08).
**Fontes:** §6.1; `docs/pesquisas/11-08-arte.md`.

## Contexto

O editor tem lista fechada de 11 ferramentas de pixel indexado; não há pincéis
complexos, filtros/ajustes nem blend modes no sidecar. O PSD merged composite
8-bit RGB/RGBA/Grayscale (raw/PackBits) já é importado de forma limitada e
convertido para a paleta (até 255 cores; resto aproximado); PSD 16-bit, CMYK e
formatos como `.ora` falham com E170. Ferramentas externas continuam o caminho
para edição avançada via PNG+TOML.

## Decisão

- Manter fora do v1: pincéis complexos, filtros/ajustes, PSD em camadas/outros
  formatos de intercâmbio.
- Registrar o PSD merged-composite 8-bit como exceção limitada existente, sem
  prometer camadas, preservação RGB exata ou codecs adicionais.
- Nenhuma promessa de suporte nas docs de release; qualquer abertura futura
  exige revisão de escopo, análise de perda de dados/licença e protótipo.

## Consequências

Nenhuma dependência nova; interoperabilidade preservada via PNG+TOML e avisos
E170 com correção de exportação.
