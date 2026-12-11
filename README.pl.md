# Arke po polsku (fork)

To jest fork [Koimsurai/Arke](https://github.com/Koimsurai/Arke): spolszczona wersja Arke
z kilkoma dodatkami do menu kontekstowego. Wszystko inne jest jak w oryginale.

## Co dodaje

- **Język polski:** wszystkie teksty interfejsu (`crates/*/locales/*.yml`, klucz `pl`), polskie
  formy liczby mnogiej (1 plik, 2 pliki, 5 plików: klucze `*_few` dla 2-4, 22-24...),
  wybór „Polski” w Ustawieniach › Ogólne, a na polskim Windowsie włącza się sam.
- **Menu Windows od razu:** przy rozwiniętym „Więcej opcji” menu pokazuje od razu pozycje
  z poprzedniego odczytu dla tego samego typu (folder, plik o tym rozszerzeniu, tło folderu)
  i podmienia je, gdy rozszerzenia Windows skończą się wczytywać (zwykle 0,6-1,4 s).
  Kliknięta w tym czasie pozycja uruchamia się, gdy menu jest już wczytane.
- **Tylko menu Windows** (Ustawienia › Menu kontekstowe): menu kontekstowe to samo menu
  Windows, rozwinięte jak po kliknięciu „Więcej opcji”, bez własnych pozycji Arke.
- **Włącz wszystko / Wyłącz wszystko** dla pozycji Arke w menu kontekstowym.

Wersja bazowa: Arke 0.12.3.
