# Bouncy Castle (through Kadb) names LDAP classes Android does not have.
-dontwarn javax.naming.**
# Its provider finds these by name.
-keep class org.bouncycastle.jcajce.provider.asymmetric.X509* { *; }
-keep class org.bouncycastle.jcajce.provider.asymmetric.x509.** { *; }
-keep class org.bouncycastle.jcajce.provider.asymmetric.RSA* { *; }
-keep class org.bouncycastle.jcajce.provider.asymmetric.rsa.** { *; }
