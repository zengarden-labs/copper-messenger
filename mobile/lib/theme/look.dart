// Flutter's theme from a Look: the Copper look (discussion 2026-12-12-phone-shapes: Google
// Sans, buttons slanted and torn with the ink shadow, or round) on flat fills, with
// Material's tints and elevation taken out.
import 'package:flutter/material.dart';

import 'palette.dart';
import 'shape.dart';

const font = 'Google Sans';

ThemeData themeOf(Look l) {
  final OutlinedBorder shape = l.slanted
      ? CopperBorder(kind: Kind.button, slanted: true, seed: 7, ink: l.ink)
      : const StadiumBorder();
  final OutlinedBorder outline = l.slanted
      ? CopperBorder(kind: Kind.button, slanted: true, seed: 11, torn: false, rim: l.hair)
      : StadiumBorder(side: BorderSide(color: l.hair));
  final scheme = ColorScheme(
    brightness: l.p.dark ? Brightness.dark : Brightness.light,
    primary: l.accent,
    onPrimary: l.background,
    secondary: l.accent,
    onSecondary: l.background,
    error: l.red,
    onError: l.background,
    surface: l.background,
    onSurface: l.foreground,
    surfaceContainerLowest: l.bar,
    surfaceContainerLow: l.panel,
    surfaceContainer: l.panel,
    surfaceContainerHigh: l.raised,
    surfaceContainerHighest: l.raised,
    primaryContainer: l.mine,
    onPrimaryContainer: l.bright,
    outline: l.hair,
    outlineVariant: l.hair,
    surfaceTint: Colors.transparent,
  );
  final border = OutlineInputBorder(
      borderRadius: BorderRadius.circular(l.radius), borderSide: BorderSide(color: l.hair));
  return ThemeData(
    colorScheme: scheme,
    fontFamily: font,
    scaffoldBackgroundColor: l.background,
    canvasColor: l.background,
    dividerColor: l.hair,
    splashFactory: NoSplash.splashFactory,
    appBarTheme: AppBarTheme(
      backgroundColor: l.bar,
      foregroundColor: l.bright,
      elevation: 0,
      scrolledUnderElevation: 0,
      surfaceTintColor: Colors.transparent,
      titleTextStyle: TextStyle(fontFamily: font, fontSize: 19, fontWeight: FontWeight.w700, color: l.bright),
      shape: Border(bottom: BorderSide(color: l.hair)),
    ),
    dividerTheme: DividerThemeData(color: l.hair, thickness: 1, space: 1),
    listTileTheme: ListTileThemeData(
      tileColor: l.panel,
      textColor: l.foreground,
      iconColor: l.bright,
      titleTextStyle: TextStyle(fontFamily: font, fontSize: 16, fontWeight: FontWeight.w500, color: l.bright),
      subtitleTextStyle: TextStyle(fontFamily: font, fontSize: 14, color: l.quiet),
      leadingAndTrailingTextStyle: TextStyle(fontFamily: font, fontSize: 12, color: l.quiet),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
          backgroundColor: l.fill,
          foregroundColor: l.onFill,
          shape: shape,
          elevation: 0,
          padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 10),
          textStyle: const TextStyle(fontFamily: font, fontWeight: FontWeight.w700)),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
          foregroundColor: l.bright,
          side: l.slanted ? BorderSide.none : BorderSide(color: l.hair),
          shape: outline,
          padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10)),
    ),
    textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
            foregroundColor: l.accent, textStyle: const TextStyle(fontFamily: font, fontWeight: FontWeight.w700))),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      backgroundColor: l.fill,
      foregroundColor: l.onFill,
      elevation: 0,
      focusElevation: 0,
      hoverElevation: 0,
      highlightElevation: 0,
      shape: l.slanted ? CopperBorder(kind: Kind.button, slanted: true, seed: 3, ink: l.ink) : const CircleBorder(),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: l.panel,
      hintStyle: TextStyle(color: l.quiet),
      border: border,
      enabledBorder: border,
      focusedBorder: border.copyWith(borderSide: BorderSide(color: l.accent)),
      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: l.accent, linearTrackColor: l.hair),
    radioTheme: RadioThemeData(fillColor: WidgetStatePropertyAll(l.accent)),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? l.background : l.quiet),
      trackColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? l.accent : l.raised),
    ),
    snackBarTheme: SnackBarThemeData(
        backgroundColor: l.raised, contentTextStyle: TextStyle(fontFamily: font, color: l.bright)),
    iconTheme: IconThemeData(color: l.bright),
  );
}
