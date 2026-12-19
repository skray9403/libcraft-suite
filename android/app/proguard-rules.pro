# Preserve JNI native methods and bridge class under R8
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
-keep class io.github.skray9403.libcraft.NativeBridge {
    *;
}
