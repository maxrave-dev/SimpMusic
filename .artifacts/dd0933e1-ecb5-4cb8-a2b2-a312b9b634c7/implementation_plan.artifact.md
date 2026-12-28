# UI & Visual Design Refinement Plan

Improve the overall visual polish, glassmorphism depth, card styling, and interactive animations across key UI components of SimpMusic.

## User Review Required

> [!NOTE]
> These enhancements focus on high-fidelity Material 3 design polish, richer glassmorphic gradients, refined tactile feedback, and enhanced visual contrast across bottom sheets and cards.

## Proposed Changes

### [UI Components]

#### [MODIFY] [MixesBottomSheet.kt](file:///Users/account/Documents/Simp Music Repo/composeApp/src/commonMain/kotlin/com/maxrave/simpmusic/ui/component/MixesBottomSheet.kt)
- Enhance the visual elevation and gradient depth of the DJ Mixes bottom sheet container and track rows.

#### [MODIFY] [QueueSheet.kt](file:///Users/account/Documents/Simp Music Repo/composeApp/src/commonMain/kotlin/com/maxrave/simpmusic/ui/component/queue/QueueSheet.kt)
- Polish queue panel glassmorphism and card elevation for consistency with the rest of the player interface.

## Verification Plan

### Automated Tests
- Run Gradle builds for `:composeApp` and `:androidApp` to verify compilation and resource integrity.

### Manual Verification
- Deploy to device/emulator and verify that the UI components render with the refined glassmorphism and smooth contrast.
