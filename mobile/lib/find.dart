// Finding someone to talk to: a username (Jami's name server), a Jami id, or a GitHub
// name (`gh:alice`, the Jami accounts in their public copper.json gist, as the desktop's
// crates/copper/src/github.rs reads it).
import 'dart:convert';

import 'package:http/http.dart' as http;

class Found {
  Found(this.uri, {this.username = '', this.github = '', this.label = ''});

  /// Their Jami id.
  final String uri;
  final String username;

  /// The GitHub login that lists this account, when found through GitHub.
  final String github;

  /// The account's label in their copper.json.
  final String label;
}

class FindFailure implements Exception {
  FindFailure(this.message);
  final String message;
  @override
  String toString() => message;
}

final _jamiId = RegExp(r'^[0-9a-f]{40}$');
final _login = RegExp(r'^[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}$');
const _timeout = Duration(seconds: 15);

/// Who `query` names: one account, or a GitHub user's listed accounts.
Future<List<Found>> find(String query) async {
  var q = query.trim();
  if (q.isEmpty) return [];
  for (final p in ['jami:', 'ring:']) {
    if (q.toLowerCase().startsWith(p)) q = q.substring(p.length);
  }
  if (q.toLowerCase().startsWith('gh:')) return _github(q.substring(3).trim());
  if (q.toLowerCase().startsWith('github.com/')) return _github(q.substring(11).trim());
  if (_jamiId.hasMatch(q.toLowerCase())) return [Found(q.toLowerCase())];
  return [await _username(q.startsWith('@') ? q.substring(1) : q)];
}

Future<Found> _username(String name) async {
  final http.Response r;
  try {
    r = await http.get(Uri.https('ns.jami.net', '/name/${Uri.encodeComponent(name)}')).timeout(_timeout);
  } catch (_) {
    throw FindFailure('The name server did not answer: try again');
  }
  if (r.statusCode == 404 || r.statusCode == 400) throw FindFailure('Nobody is called $name');
  if (r.statusCode != 200) throw FindFailure('The name server answered ${r.statusCode}');
  final body = jsonDecode(r.body) as Map<String, dynamic>;
  // ns.jami.net answers `addr`; other name servers may say `address`.
  final address = body['addr'] ?? body['address'];
  if (address is! String || address.isEmpty) throw FindFailure('Nobody is called $name');
  return Found(address.toLowerCase().replaceFirst(RegExp('^(jami|ring):'), ''), username: name);
}

Future<Object?> _get(String url) async {
  final http.Response r;
  try {
    r = await http.get(Uri.parse(url), headers: {'Accept': 'application/vnd.github+json'}).timeout(_timeout);
  } catch (_) {
    throw FindFailure('GitHub did not answer: try again');
  }
  if (r.statusCode == 404) return null;
  if (r.statusCode == 403 || r.statusCode == 429) throw FindFailure('GitHub asks to wait a little: try again later');
  if (r.statusCode != 200) throw FindFailure('GitHub answered ${r.statusCode}');
  return jsonDecode(r.body);
}

Future<List<Found>> _github(String login) async {
  if (login.startsWith('@')) login = login.substring(1);
  if (!_login.hasMatch(login)) throw FindFailure('$login is not a GitHub name');
  final user = await _get('https://api.github.com/users/$login');
  if (user is! Map<String, dynamic>) throw FindFailure('No GitHub user $login');
  final id = user['id'];
  final gists = await _get('https://api.github.com/users/$login/gists?per_page=100');
  String? raw;
  for (final g in gists is List ? gists : const []) {
    final files = (g as Map<String, dynamic>)['files'] as Map<String, dynamic>? ?? {};
    final f = files['copper.json'] ?? files['joma.json'];
    if (f is Map<String, dynamic> && f['raw_url'] is String) {
      raw = f['raw_url'] as String;
      break;
    }
  }
  if (raw == null) throw FindFailure('$login has not listed a Copper account on GitHub');
  final profile = await _get(raw);
  if (profile is! Map<String, dynamic>) throw FindFailure('$login\'s copper.json could not be read');
  // The gist must be this user's own (the id the desktop pins).
  final gid = profile['github_id'];
  if (gid is int && gid != 0 && id is int && gid != id) throw FindFailure('$login\'s copper.json names another GitHub user');
  final found = [
    for (final a in (profile['accounts'] as List?) ?? const [])
      if (a is Map<String, dynamic> && a['jami'] is String && (a['jami'] as String).isNotEmpty)
        Found((a['jami'] as String).toLowerCase(), github: login, label: a['label'] as String? ?? ''),
  ];
  if (found.isEmpty) throw FindFailure('$login has not listed a Copper account on GitHub');
  return found;
}
