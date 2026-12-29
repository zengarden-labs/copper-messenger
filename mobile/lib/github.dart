// Copper's GitHub App (crates/copper/github-app.json): the device flow and the backup
// repository's files, as Android's CopperRestoreActivity and iOS's GitHub.swift do it. The
// token stays in memory.
import 'dart:convert';
import 'dart:io';

import 'package:http/http.dart' as http;

const clientId = 'Iv23liiV6E1tE6ePUfr7';
const installUrl = 'https://github.com/apps/copper-messenger/installations/new';
const backupRepo = 'copper-backup';
const _agent = 'copper-flutter';

class GitHubFailure implements Exception {
  GitHubFailure(this.message);
  final String message;
  @override
  String toString() => message;
}

/// The backup's repository is not visible: the App sees only the repositories it was given.
class NoRepo implements Exception {
  NoRepo(this.login);
  final String login;
}

class DeviceCode {
  DeviceCode(this.device, this.user, this.uri, this.interval, this.expires);
  final String device;
  final String user;
  final Uri uri;
  final int interval;
  final DateTime expires;
}

class BackupEntry {
  BackupEntry(this.jami, this.label, this.file, {this.open = false});
  final String jami;
  final String label;
  final String file;

  /// It has no password.
  final bool open;
}

Future<Map<String, dynamic>> _post(String url, Map<String, String> form) async {
  final r = await http.post(Uri.parse(url),
      headers: {'Accept': 'application/json', 'User-Agent': _agent}, body: form);
  final v = jsonDecode(r.body);
  return v is Map<String, dynamic> ? v : {};
}

String _explain(Map<String, dynamic> r) => switch (r['error'] as String? ?? '') {
      'device_flow_disabled' => "Copper's GitHub App has the device flow off (its settings: Enable Device Flow).",
      'access_denied' => 'You cancelled the sign-in on GitHub.',
      'expired_token' => 'The code expired. Ask for a new one.',
      final e => 'GitHub: $e ${r['error_description'] ?? ''}'.trim(),
    };

Future<DeviceCode> deviceCode() async {
  final r = await _post('https://github.com/login/device/code', {'client_id': clientId});
  if (r['error'] != null) throw GitHubFailure(_explain(r));
  final device = r['device_code'], user = r['user_code'], uri = r['verification_uri'];
  if (device is! String || user is! String || uri is! String) {
    throw GitHubFailure('GitHub answered without a code');
  }
  final interval = (r['interval'] as int? ?? 5).clamp(5, 60);
  final expires = DateTime.now().add(Duration(seconds: r['expires_in'] as int? ?? 900));
  return DeviceCode(device, user, Uri.parse(uri), interval, expires);
}

/// Waits until the code is typed on GitHub; the token.
Future<String> token(DeviceCode code) async {
  var every = code.interval;
  while (DateTime.now().isBefore(code.expires)) {
    await Future<void>.delayed(Duration(seconds: every));
    final Map<String, dynamic> r;
    try {
      r = await _post('https://github.com/login/oauth/access_token', {
        'client_id': clientId,
        'device_code': code.device,
        'grant_type': 'urn:ietf:params:oauth:grant-type:device_code',
      });
    } on SocketException {
      // The phone dropped the connection while you typed the code in the browser.
      continue;
    } on http.ClientException {
      continue;
    }
    final t = r['access_token'];
    if (t is String) return t;
    switch (r['error']) {
      case 'authorization_pending':
        continue;
      case 'slow_down':
        every = r['interval'] as int? ?? every + 5;
      default:
        throw GitHubFailure(_explain(r));
    }
  }
  throw GitHubFailure('The code expired. Ask for a new one.');
}

/// GET `api.github.com/<path>`; null on 404.
Future<List<int>?> api(String path, String token, {bool raw = false}) async {
  final r = await http.get(Uri.parse('https://api.github.com/$path'), headers: {
    'Authorization': 'Bearer $token',
    'Accept': raw ? 'application/vnd.github.raw' : 'application/vnd.github+json',
    'User-Agent': _agent,
  });
  return switch (r.statusCode) {
    >= 200 && < 300 => r.bodyBytes,
    404 => null,
    401 => throw GitHubFailure('GitHub signed you out. Sign in again.'),
    final c => throw GitHubFailure('GitHub answered $c'),
  };
}

/// Your login and the accounts in index.json of `<login>/copper-backup`.
Future<(String, List<BackupEntry>)> backups(String token) async {
  final user = await api('user', token);
  final login = user == null ? null : (jsonDecode(utf8.decode(user)) as Map)['login'];
  if (login is! String) throw GitHubFailure('GitHub did not say who you are');
  final index = await api('repos/$login/$backupRepo/contents/index.json', token, raw: true);
  if (index == null) throw NoRepo(login);
  final accounts = ((jsonDecode(utf8.decode(index)) as Map)['accounts'] as List? ?? [])
      .whereType<Map>()
      .where((a) => a['jami'] is String && a['file'] is String)
      .map((a) => BackupEntry(a['jami'], a['label'] as String? ?? '', a['file'], open: a['open'] == true))
      .toList();
  return (login, accounts);
}

/// One backup file of the repository.
Future<List<int>> backupFile(String login, String file, String token) async {
  final data = await api('repos/$login/$backupRepo/contents/$file', token, raw: true);
  if (data == null) throw GitHubFailure('$file is in the index but not in the repository');
  return data;
}

/// PUT a file in `<login>/copper-backup`.
Future<void> _put(String login, String file, List<int> bytes, String token, String message) async {
  final url = Uri.parse('https://api.github.com/repos/$login/$backupRepo/contents/$file');
  final headers = {'Authorization': 'Bearer $token', 'Accept': 'application/vnd.github+json', 'User-Agent': _agent};
  final old = await http.get(url, headers: headers);
  final sha = old.statusCode == 200 ? (jsonDecode(old.body) as Map)['sha'] : null;
  final r = await http.put(url,
      headers: headers, body: jsonEncode({'message': message, 'content': base64Encode(bytes), 'sha': ?sha}));
  if (r.statusCode >= 300) throw GitHubFailure('GitHub answered ${r.statusCode} saving $file');
}

/// Is the backup's repository there, seen by the App, and private?
Future<String> backupLogin(String token) async {
  final user = await api('user', token);
  final login = user == null ? null : (jsonDecode(utf8.decode(user)) as Map)['login'];
  if (login is! String) throw GitHubFailure('GitHub did not say who you are');
  final repo = await api('repos/$login/$backupRepo', token);
  if (repo == null) throw NoRepo(login);
  if ((jsonDecode(utf8.decode(repo)) as Map)['private'] != true) {
    throw GitHubFailure('github.com/$login/$backupRepo is public: Copper does not write there. Make it private.');
  }
  return login;
}

/// Save one account's sealed backup, and its line in index.json (`copper-backup`'s Index).
Future<void> saveBackup(String login, String token, {required String jami, required String label, required List<int> sealed, required bool open}) async {
  final old = await api('repos/$login/$backupRepo/contents/index.json', token, raw: true);
  final index = old == null ? <String, dynamic>{} : jsonDecode(utf8.decode(old)) as Map<String, dynamic>;
  final file = '$jami.copperbk';
  await _put(login, file, sealed, token, 'backup of $label');
  final accounts = [
    for (final a in (index['accounts'] as List? ?? const []).whereType<Map>())
      if (a['jami'] != jami) a,
    {
      'jami': jami,
      'label': label,
      'file': file,
      'created': DateTime.now().millisecondsSinceEpoch ~/ 1000,
      'size': sealed.length,
      if (open) 'open': true,
    },
  ];
  await _put(login, 'index.json', utf8.encode(const JsonEncoder.withIndent('  ').convert({'copper': 1, 'accounts': accounts})), token,
      'update the index');
}
