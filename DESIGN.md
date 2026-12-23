---
name: Kernship
description: A macOS font manager in the quiet, neutral family of DevTrack — warm near-black or white, grey lines, ink for what is on.
colors:
  dark-ground: "#131312"
  dark-panel: "#1C1C1B"
  dark-panel-hi: "#252523"
  dark-sel-fill: "#2B2B29"
  dark-field: "#161615"
  dark-menu: "#1C1C1B"
  dark-rail: "#181817"
  dark-rail-ink: "#EEEDE9"
  dark-rail-dim: "#A6A59E"
  dark-rail-hover: "#252523"
  dark-rail-icon: "#A6A59E"
  dark-band: "#2B2B29"
  dark-band-ink: "#EEEDE9"
  dark-ink: "#EEEDE9"
  dark-dim: "#A6A59E"
  dark-faint: "#8C8B85"
  dark-rule: "#2E2E2B"
  dark-rule-strong: "#464642"
  dark-danger: "#FF6166"
  light-ground: "#FFFFFF"
  light-panel: "#F7F7F7"
  light-panel-hi: "#F0F0F0"
  light-sel-fill: "#E5E5E5"
  light-field: "#FFFFFF"
  light-menu: "#FFFFFF"
  light-rail: "#FAFAFA"
  light-rail-ink: "#171717"
  light-rail-dim: "#666666"
  light-rail-hover: "#F2F2F2"
  light-rail-icon: "#666666"
  light-band: "#EBEBEB"
  light-band-ink: "#171717"
  light-ink: "#171717"
  light-dim: "#666666"
  light-faint: "#737373"
  light-rule: "#E5E5E5"
  light-rule-strong: "#C9C9C9"
  light-danger: "#C62A2F"
typography:
  headline:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "18px"
    fontWeight: 600
  title:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "16px"
    fontWeight: 600
  section:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "14px"
    fontWeight: 600
  field:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "14px"
    fontWeight: 400
  body:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "13px"
    fontWeight: 400
  small:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "11.5px"
    fontWeight: 400
  label:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "13px"
    fontWeight: 500
  rail-row:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "13.5px"
    fontWeight: 500
  count:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "13px"
    fontWeight: 600
  action:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "13.5px"
    fontWeight: 600
  group-label:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "12px"
    fontWeight: 600
  status-word:
    fontFamily: "Geist, SF Pro, Helvetica, sans-serif"
    fontSize: "11.5px"
    fontWeight: 600
rounded:
  none: "0px"
  chip: "4px"
  control: "5px"
  card: "6px"
  float: "8px"
spacing:
  xs: "6px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  pane: "18px"
components:
  rail:
    backgroundColor: "{colors.dark-rail}"
    textColor: "{colors.dark-rail-ink}"
    width: "210px"
    rounded: "{rounded.none}"
  rail-light:
    backgroundColor: "{colors.light-rail}"
    textColor: "{colors.light-rail-ink}"
    width: "210px"
    rounded: "{rounded.none}"
  rail-row:
    textColor: "{colors.dark-rail-ink}"
    typography: "{typography.rail-row}"
    height: "32px"
    rounded: "{rounded.none}"
  rail-row-hover:
    backgroundColor: "{colors.dark-rail-hover}"
  rail-row-current:
    backgroundColor: "{colors.dark-band}"
    textColor: "{colors.dark-band-ink}"
    height: "32px"
    rounded: "{rounded.none}"
  rail-row-current-light:
    backgroundColor: "{colors.light-band}"
    textColor: "{colors.light-band-ink}"
    height: "32px"
    rounded: "{rounded.none}"
  rail-pictogram:
    textColor: "{colors.dark-rail-icon}"
    size: "20px"
  location-heading:
    textColor: "{colors.dark-ink}"
    typography: "{typography.title}"
    height: "32px"
  tool-button:
    backgroundColor: "{colors.dark-panel}"
    textColor: "{colors.dark-ink}"
    size: "32px"
    rounded: "{rounded.control}"
  tool-button-hover:
    backgroundColor: "{colors.dark-panel-hi}"
  tool-button-on:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
  button-primary:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
    typography: "{typography.action}"
    rounded: "{rounded.control}"
    height: "28px"
    padding: "0 14px"
  button-plain:
    backgroundColor: "{colors.dark-ground}"
    textColor: "{colors.dark-ink}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: "28px"
    padding: "0 14px"
  button-plain-hover:
    backgroundColor: "{colors.dark-panel-hi}"
  button-danger:
    backgroundColor: "{colors.dark-ground}"
    textColor: "{colors.dark-danger}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: "28px"
    padding: "0 14px"
  toggle:
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.control}"
    height: "24px"
    padding: "0 6px"
  toggle-on:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
  font-card:
    backgroundColor: "{colors.dark-panel}"
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.card}"
  font-card-hover:
    backgroundColor: "{colors.dark-panel-hi}"
  font-card-selected:
    backgroundColor: "{colors.dark-ground}"
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.card}"
  list-row-selected:
    backgroundColor: "{colors.dark-sel-fill}"
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.chip}"
  chip:
    backgroundColor: "{colors.dark-panel}"
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.chip}"
    height: "24px"
    padding: "0 9px"
  chip-on:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
  search-field:
    backgroundColor: "{colors.dark-field}"
    textColor: "{colors.dark-ink}"
    typography: "{typography.field}"
    rounded: "{rounded.control}"
    height: "32px"
  checkbox:
    backgroundColor: "{colors.dark-field}"
    size: "16px"
    rounded: "{rounded.chip}"
  checkbox-on:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
  menu:
    backgroundColor: "{colors.dark-menu}"
    textColor: "{colors.dark-ink}"
    typography: "{typography.body}"
    rounded: "{rounded.float}"
    width: "236px"
    padding: "5px"
  menu-row-hover:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
    height: "24px"
  preview-bar:
    backgroundColor: "{colors.dark-ground}"
    borderColor: "{colors.dark-rule-strong}"
    textColor: "{colors.dark-ink}"
    rounded: "{rounded.float}"
    height: "75px"
    width: "520px"
  toast:
    backgroundColor: "{colors.dark-ink}"
    textColor: "{colors.dark-ground}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: "30px"
    padding: "0 14px"
---

# Design System: Kernship

## Overview

**Creative North Star: "Quiet Workbench"**

Kernship shares its look with DevTrack, the other Brainup app: a neutral workbench where the fonts are the only thing with character. The dark appearance is a warm near-black, never pure black, in small steps that keep the layers apart (ground, sidebar, cards, menus); the light appearance is white with grey lines. There is no accent colour: what is on is an ink fill with ground lettering, what is selected is a quiet grey fill, and state is a shape plus a word. The tokens below are read from the shipped source, `src/theme.rs`.

**Key Characteristics:**
- No accent colour: neutral greys in both appearances; ink (off-white or near-black) for what is on.
- The sidebar is one step above the ground; the current source is a grey row that fades in (it does not slide).
- Sidebar pictograms are line drawings in grey, without a tile.
- The toolbar shows where you are as a heading, not a box: the source in SemiBold, the selection in grey, and what the list holds ("1,961 families · 7,986 styles · 74 active").
- One typeface, Geist, in Regular, Medium and SemiBold (Geist Mono for code and font names), at 95% of the sizes written in the code, as in DevTrack.
- Every hover, selection and appearance change fades over 200 ms; nothing slides, bounces or scales.

## Colors

Two neutral scales; each role exists once per appearance, and the app blends between the two over 200 ms when the appearance changes. The dark values are DevTrack's.

- **Ground** (`dark-ground`, `light-ground`): the window behind the fonts, and the lettering on any ink fill.
- **Rail** (`dark-rail`, `light-rail`): the sidebar, one step above the ground. **Rail Hover** under the pointer; **Band** (`dark-band`, `light-band`) for the current source, with **Band Ink** lettering.
- **Rail Ink / Rail Dim / Rail Icon**: names, group labels, and the line-drawn pictograms and tally marks (grey).
- **Panel / Panel High**: font cards, toolbar controls, the right pane; Panel High under the pointer.
- **Selection Grey** (`sel-fill`): selected rows of a list or table, selected text.
- **Field** and **Menu**: text fields; menus, popovers, dialogs, the settings window.
- **Ink**: lettering, frames, and the fill of everything that is on.
- **Dim / Faint**: secondary lettering and the location's details; disabled lettering and separators.
- **Rule / Rule Strong**: hairlines between rows and sections; the frame of fields, popovers, windows and the preview bar.
- **Danger**: the frame and lettering of a button that deletes, and error text; never a fill.

### Named Rules
**The No Accent Rule.** No yellow, amber, blue or any other hue in the interface. Colour belongs to the fonts.

**The Ink Is On Rule.** What is on is an ink fill with ground lettering: the active toolbar button, the current view, the tab, the sample in use, a ticked checkbox, the menu row under the pointer, the primary button.

**The Shape And Word Rule.** State is never carried by colour. A font's status is a mark and its word (Active filled disc, Temporary half disc, Auto disc in ring, Off empty ring, Downloading open ring).

## Typography

**Interface:** Geist Regular, Medium and SemiBold (SIL OFL, `assets/fonts`, compiled into the binary; the macOS system font stands behind it for scripts it lacks). SemiBold is the strongest weight: what the code calls bold is SemiBold.
**Code and font names:** Geist Mono.

Weight, not size, separates what you read from what you count: names are Medium, numbers and states that are on are SemiBold, prose is Regular. Sizes in the code run from 11.5 to 18 pt and are drawn at 95%.

## Layout

A fixed shell of edge-to-edge regions: the sidebar (210 pt by default, 170 to 380 pt), a 52 pt toolbar whose controls are 32 pt high (size slider, location heading, style bar, Grid/List, Convert, Info, search), the content, and a right pane of 260 to 520 pt. The preview bar floats over the content near its foot. Sidebar rows are 32 pt, indented 14 pt per level; the grid's rhythm is 12 pt.

## Elevation & Depth

Flat by default; depth is tonal (ground, rail, panel, panel high). Only what floats casts a soft black shadow: menus, popovers, dialogs, the preview bar.

## Shapes

0 for the sidebar and its rows, 4 pt for chips and checkboxes, 5 pt for buttons, fields and toolbar controls, 6 pt for cards, 8 pt for what floats. Lines are 1 pt hairlines; a selected card has a 2.5 pt ink frame; keyboard focus is a 2 pt ring outside the control. Icons are drawn with 1.25 to 1.5 pt strokes.

## Components

- **Sidebar row:** 32 pt; chevron, grey line pictogram, name in Medium 13.5, count in SemiBold at 70% opacity. Hover fills with Rail Hover; the current source fills with Band in place, fading over 200 ms.
- **Location heading:** the source in SemiBold 16 ink, then "›" and the family and style in Regular 13.5 Dim; at the right, in Dim, families, styles and how many are active. No fill and no frame.
- **Buttons:** primary is an ink fill with ground lettering; plain is a 1 pt ink frame; danger frames in Danger.
- **Font cards:** Panel, Panel High on hover, 2.5 pt ink frame when selected; status mark and word in the header.
- **Preview bar:** Ground with a 1 pt Rule Strong frame, 8 pt radius.
- **Dialogs:** Menu fill. *Missing Fonts* closes by itself after five minutes; *Update Ready* offers Restart Now or Later.

## Do's and Don'ts

### Do:
- **Do** keep the interface neutral and let the fonts carry the colour.
- **Do** show what is on as an ink fill with ground lettering.
- **Do** pair every status mark with its word wherever there is room.
- **Do** set the interface in Geist, with numbers and live states in SemiBold.
- **Do** fade state changes over 200 ms, in place.

### Don't:
- **Don't** reintroduce an accent colour, including yellow or amber.
- **Don't** draw the location as a box or field: it is a heading.
- **Don't** animate a selection sliding from one place to another.
- **Don't** give cards, panes, the sidebar or the toolbar a shadow.
