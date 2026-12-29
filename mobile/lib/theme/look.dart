// Flutter's theme from a Look: Inter, titles in Space Grotesk, flat fills, square areas,
// slanted main buttons; Material's tints and elevation taken out.
import 'package:flutter/material.dart';

import 'palette.dart';
import 'shape.dart';

const font = 'Inter';
const titleFont = 'Space Grotesk';

ThemeData themeOf(Look l) {
  const square = RoundedRectangleBorder();
  final scheme = ColorScheme(
    brightness: l.p.dark ? Brightness.dark : Brightness.light,
    primary: l.fill,
    onPrimary: l.onFill,
    secondary: l.fill,
    onSecondary: l.onFill,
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
  final border = OutlineInputBorder(borderRadius: BorderRadius.zero, borderSide: BorderSide(color: l.hair));
  return ThemeData(
    colorScheme: scheme,
    fontFamily: font,
    scaffoldBackgroundColor: l.background,
    canvasColor: l.background,
    dividerColor: l.hair,
    splashFactory: NoSplash.splashFactory,
    appBarTheme: AppBarTheme(
      backgroundColor: l.background,
      foregroundColor: l.bright,
      elevation: 0,
      scrolledUnderElevation: 0,
      surfaceTintColor: Colors.transparent,
      titleTextStyle: TextStyle(fontFamily: titleFont, fontSize: 20, fontWeight: FontWeight.w700, color: l.bright),
      shape: Border(bottom: BorderSide(color: l.hair)),
    ),
    dividerTheme: DividerThemeData(color: l.hair, thickness: 1, space: 1),
    listTileTheme: ListTileThemeData(
      minTileHeight: 56,
      horizontalTitleGap: 14,
      textColor: l.foreground,
      iconColor: l.bright,
      titleTextStyle: TextStyle(fontFamily: font, fontSize: 16, color: l.bright),
      subtitleTextStyle: TextStyle(fontFamily: font, fontSize: 14, color: l.quiet),
      leadingAndTrailingTextStyle: TextStyle(fontFamily: font, fontSize: 13, color: l.quiet),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
          backgroundColor: l.fill,
          foregroundColor: l.onFill,
          shape: const SlantBorder(),
          elevation: 0,
          minimumSize: const Size(0, 44),
          padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 10),
          textStyle: const TextStyle(fontFamily: font, fontSize: 16, fontWeight: FontWeight.w600)),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
          backgroundColor: l.raised,
          foregroundColor: l.bright,
          side: BorderSide.none,
          shape: square,
          minimumSize: const Size(0, 44),
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 10),
          textStyle: const TextStyle(fontFamily: font, fontSize: 16)),
    ),
    textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
            foregroundColor: l.accent,
            shape: square,
            minimumSize: const Size(44, 44),
            textStyle: const TextStyle(fontFamily: font, fontSize: 16, fontWeight: FontWeight.w600))),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      backgroundColor: l.fill,
      foregroundColor: l.onFill,
      elevation: 0,
      focusElevation: 0,
      hoverElevation: 0,
      highlightElevation: 0,
      shape: const SlantBorder(),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: l.well,
      hintStyle: TextStyle(color: l.quiet),
      border: border,
      enabledBorder: border,
      focusedBorder: border.copyWith(borderSide: BorderSide(color: l.accent)),
      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: l.card,
      surfaceTintColor: Colors.transparent,
      shape: square,
      titleTextStyle: TextStyle(fontFamily: titleFont, fontSize: 20, fontWeight: FontWeight.w700, color: l.bright),
      contentTextStyle: TextStyle(fontFamily: font, fontSize: 16, height: 1.45, color: l.bright),
    ),
    bottomSheetTheme: BottomSheetThemeData(backgroundColor: l.card, surfaceTintColor: Colors.transparent, shape: square),
    popupMenuTheme: PopupMenuThemeData(color: l.card, surfaceTintColor: Colors.transparent, shape: square),
    checkboxTheme: CheckboxThemeData(
      shape: square,
      side: BorderSide(color: l.quiet, width: 1.5),
      fillColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? l.fill : Colors.transparent),
      checkColor: WidgetStatePropertyAll(l.onFill),
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: l.bar,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      height: 64,
      indicatorColor: Colors.transparent,
      overlayColor: const WidgetStatePropertyAll(Colors.transparent),
      iconTheme: WidgetStateProperty.resolveWith((s) => IconThemeData(color: s.contains(WidgetState.selected) ? l.accent : l.quiet)),
      labelTextStyle: WidgetStateProperty.resolveWith((s) => TextStyle(
          fontFamily: font, fontSize: 12, fontWeight: FontWeight.w500, color: s.contains(WidgetState.selected) ? l.accent : l.quiet)),
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: l.accent, linearTrackColor: l.hair),
    radioTheme: RadioThemeData(fillColor: WidgetStatePropertyAll(l.accent)),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? l.onFill : l.quiet),
      trackColor: WidgetStateProperty.resolveWith((s) => s.contains(WidgetState.selected) ? l.fill : l.raised),
      trackOutlineColor: const WidgetStatePropertyAll(Colors.transparent),
    ),
    snackBarTheme: SnackBarThemeData(
        behavior: SnackBarBehavior.floating, shape: square, backgroundColor: l.raised, contentTextStyle: TextStyle(fontFamily: font, color: l.bright)),
    iconTheme: IconThemeData(color: l.bright),
  );
}
