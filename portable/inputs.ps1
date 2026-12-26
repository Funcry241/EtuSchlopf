$ErrorActionPreference = 'Stop'
$headers = @{ Authorization = "Bearer $env:GH_TOKEN"; Accept = 'application/vnd.github.raw+json' }
$url = "https://api.github.com/repos/$env:GITHUB_REPOSITORY/contents/proben-$env:GITHUB_RUN_ID-$env:GITHUB_RUN_ATTEMPT.bin?ref=satzmaus/windows-$env:ETU_REV"
$path = "$env:RUNNER_TEMP/inputs.bin"
for ($i=0; $i -lt 60; $i++) {
    try { Invoke-WebRequest -Headers $headers -Uri $url -OutFile $path; break }
    catch { if ($_.Exception.Response.StatusCode -ne 404) { throw }; Start-Sleep 15 }
}
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Security.Cryptography;
public static class InputArchive {
  public static void Open(string tmp) {
    using var k = ECDiffieHellman.Create();
    string file = Path.Combine(tmp,"key.p8");
    k.ImportPkcs8PrivateKey(File.ReadAllBytes(file),out _);
    File.Delete(file);
    byte[] data = File.ReadAllBytes(Path.Combine(tmp,"inputs.bin"));
    using var peer = ECDiffieHellman.Create();
    peer.ImportSubjectPublicKeyInfo(data.AsSpan(0,91),out _);
    var key = k.DeriveKeyFromHash(peer.PublicKey,HashAlgorithmName.SHA256);
    var plain = new byte[data.Length-119];
    using var aes = new AesGcm(key,16);
    aes.Decrypt(data.AsSpan(91,12),data.AsSpan(103,plain.Length),data.AsSpan(data.Length-16),plain);
    File.WriteAllBytes(Path.Combine(tmp,"proben.zip"),plain);
  }
}
'@
[InputArchive]::Open($env:RUNNER_TEMP)
