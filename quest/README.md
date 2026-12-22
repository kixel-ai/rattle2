# rattle2 questline

## Goal

Find out whether a function proven in Rattle can usefully run outside Rattle: as C on any platform, and from there in other languages.

## Plan

- **m0** was the spike. It worked, as the [README](/README.md) shows.
- **m1** builds on it. Translating programs that allocate comes first, since almost every real one does.
