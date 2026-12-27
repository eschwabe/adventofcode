package advent

import java.io.File

/** A file in the local, gitignored `inputs/` directory. Gradle runs everything from `2019/`. */
fun inputFile(name: String) = File("inputs", name)
