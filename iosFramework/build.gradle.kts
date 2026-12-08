plugins {
    alias(libs.plugins.kotlin.multiplatform)
}

// The framework the Xcode app links. It holds only what Swift calls (src/iosMain), with composeApp linked
// in but not exported. Built from composeApp itself, the framework exported every public declaration of the
// app to Objective-C (1,024 classes, 229 protocols, 6,822 methods, for 9 functions and 3 types Swift uses):
// each one needs a bridge, and each one keeps its code alive through the Release link's whole-program pass.
kotlin {
    listOf(iosArm64(), iosSimulatorArm64()).forEach { iosTarget ->
        iosTarget.binaries.framework {
            baseName = "ComposeApp"
            isStatic = true
        }
    }

    sourceSets {
        iosMain.dependencies {
            implementation(projects.composeApp)
        }
    }
}
