plugins {
    kotlin("jvm") version "2.5.0"
    id("org.jlleitschuh.gradle.ktlint") version "15.0.1"
    application
}

repositories {
    mavenCentral()
}

dependencies {
    testImplementation(kotlin("test"))
}

kotlin {
    jvmToolchain(21)
    compilerOptions {
        allWarningsAsErrors = true
    }
}

application {
    mainClass = "advent.MainKt"
}

tasks.test {
    useJUnitPlatform()
    // Rerun when a local example is added or changed.
    inputs.dir("inputs")
    inputs.property("requireInputs", providers.environmentVariable("AOC_REQUIRE_INPUTS").orElse(""))
}
