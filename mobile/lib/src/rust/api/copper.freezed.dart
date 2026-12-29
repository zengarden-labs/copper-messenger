// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'copper.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$CopperEvent {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'CopperEvent()';
}


}

/// @nodoc
class $CopperEventCopyWith<$Res>  {
$CopperEventCopyWith(CopperEvent _, $Res Function(CopperEvent) __);
}


/// Adds pattern-matching-related methods to [CopperEvent].
extension CopperEventPatterns on CopperEvent {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( CopperEvent_AccountsChanged value)?  accountsChanged,TResult Function( CopperEvent_Joining value)?  joining,TResult Function( CopperEvent_DeviceAdded value)?  deviceAdded,TResult Function( CopperEvent_Registration value)?  registration,TResult Function( CopperEvent_ConversationReady value)?  conversationReady,TResult Function( CopperEvent_ConversationRequest value)?  conversationRequest,TResult Function( CopperEvent_ConversationRemoved value)?  conversationRemoved,TResult Function( CopperEvent_Loaded value)?  loaded,TResult Function( CopperEvent_Message value)?  message,TResult Function( CopperEvent_Updated value)?  updated,TResult Function( CopperEvent_Composing value)?  composing,TResult Function( CopperEvent_Reacted value)?  reacted,TResult Function( CopperEvent_Unreacted value)?  unreacted,TResult Function( CopperEvent_Status value)?  status,TResult Function( CopperEvent_Transfer value)?  transfer,TResult Function( CopperEvent_NameFound value)?  nameFound,TResult Function( CopperEvent_Profile value)?  profile,TResult Function( CopperEvent_AccountMessage value)?  accountMessage,TResult Function( CopperEvent_IncomingCall value)?  incomingCall,TResult Function( CopperEvent_CallState value)?  callState,TResult Function( CopperEvent_Video value)?  video,TResult Function( CopperEvent_VideoStopped value)?  videoStopped,required TResult orElse(),}){
final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged() when accountsChanged != null:
return accountsChanged(_that);case CopperEvent_Joining() when joining != null:
return joining(_that);case CopperEvent_DeviceAdded() when deviceAdded != null:
return deviceAdded(_that);case CopperEvent_Registration() when registration != null:
return registration(_that);case CopperEvent_ConversationReady() when conversationReady != null:
return conversationReady(_that);case CopperEvent_ConversationRequest() when conversationRequest != null:
return conversationRequest(_that);case CopperEvent_ConversationRemoved() when conversationRemoved != null:
return conversationRemoved(_that);case CopperEvent_Loaded() when loaded != null:
return loaded(_that);case CopperEvent_Message() when message != null:
return message(_that);case CopperEvent_Updated() when updated != null:
return updated(_that);case CopperEvent_Composing() when composing != null:
return composing(_that);case CopperEvent_Reacted() when reacted != null:
return reacted(_that);case CopperEvent_Unreacted() when unreacted != null:
return unreacted(_that);case CopperEvent_Status() when status != null:
return status(_that);case CopperEvent_Transfer() when transfer != null:
return transfer(_that);case CopperEvent_NameFound() when nameFound != null:
return nameFound(_that);case CopperEvent_Profile() when profile != null:
return profile(_that);case CopperEvent_AccountMessage() when accountMessage != null:
return accountMessage(_that);case CopperEvent_IncomingCall() when incomingCall != null:
return incomingCall(_that);case CopperEvent_CallState() when callState != null:
return callState(_that);case CopperEvent_Video() when video != null:
return video(_that);case CopperEvent_VideoStopped() when videoStopped != null:
return videoStopped(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( CopperEvent_AccountsChanged value)  accountsChanged,required TResult Function( CopperEvent_Joining value)  joining,required TResult Function( CopperEvent_DeviceAdded value)  deviceAdded,required TResult Function( CopperEvent_Registration value)  registration,required TResult Function( CopperEvent_ConversationReady value)  conversationReady,required TResult Function( CopperEvent_ConversationRequest value)  conversationRequest,required TResult Function( CopperEvent_ConversationRemoved value)  conversationRemoved,required TResult Function( CopperEvent_Loaded value)  loaded,required TResult Function( CopperEvent_Message value)  message,required TResult Function( CopperEvent_Updated value)  updated,required TResult Function( CopperEvent_Composing value)  composing,required TResult Function( CopperEvent_Reacted value)  reacted,required TResult Function( CopperEvent_Unreacted value)  unreacted,required TResult Function( CopperEvent_Status value)  status,required TResult Function( CopperEvent_Transfer value)  transfer,required TResult Function( CopperEvent_NameFound value)  nameFound,required TResult Function( CopperEvent_Profile value)  profile,required TResult Function( CopperEvent_AccountMessage value)  accountMessage,required TResult Function( CopperEvent_IncomingCall value)  incomingCall,required TResult Function( CopperEvent_CallState value)  callState,required TResult Function( CopperEvent_Video value)  video,required TResult Function( CopperEvent_VideoStopped value)  videoStopped,}){
final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged():
return accountsChanged(_that);case CopperEvent_Joining():
return joining(_that);case CopperEvent_DeviceAdded():
return deviceAdded(_that);case CopperEvent_Registration():
return registration(_that);case CopperEvent_ConversationReady():
return conversationReady(_that);case CopperEvent_ConversationRequest():
return conversationRequest(_that);case CopperEvent_ConversationRemoved():
return conversationRemoved(_that);case CopperEvent_Loaded():
return loaded(_that);case CopperEvent_Message():
return message(_that);case CopperEvent_Updated():
return updated(_that);case CopperEvent_Composing():
return composing(_that);case CopperEvent_Reacted():
return reacted(_that);case CopperEvent_Unreacted():
return unreacted(_that);case CopperEvent_Status():
return status(_that);case CopperEvent_Transfer():
return transfer(_that);case CopperEvent_NameFound():
return nameFound(_that);case CopperEvent_Profile():
return profile(_that);case CopperEvent_AccountMessage():
return accountMessage(_that);case CopperEvent_IncomingCall():
return incomingCall(_that);case CopperEvent_CallState():
return callState(_that);case CopperEvent_Video():
return video(_that);case CopperEvent_VideoStopped():
return videoStopped(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( CopperEvent_AccountsChanged value)?  accountsChanged,TResult? Function( CopperEvent_Joining value)?  joining,TResult? Function( CopperEvent_DeviceAdded value)?  deviceAdded,TResult? Function( CopperEvent_Registration value)?  registration,TResult? Function( CopperEvent_ConversationReady value)?  conversationReady,TResult? Function( CopperEvent_ConversationRequest value)?  conversationRequest,TResult? Function( CopperEvent_ConversationRemoved value)?  conversationRemoved,TResult? Function( CopperEvent_Loaded value)?  loaded,TResult? Function( CopperEvent_Message value)?  message,TResult? Function( CopperEvent_Updated value)?  updated,TResult? Function( CopperEvent_Composing value)?  composing,TResult? Function( CopperEvent_Reacted value)?  reacted,TResult? Function( CopperEvent_Unreacted value)?  unreacted,TResult? Function( CopperEvent_Status value)?  status,TResult? Function( CopperEvent_Transfer value)?  transfer,TResult? Function( CopperEvent_NameFound value)?  nameFound,TResult? Function( CopperEvent_Profile value)?  profile,TResult? Function( CopperEvent_AccountMessage value)?  accountMessage,TResult? Function( CopperEvent_IncomingCall value)?  incomingCall,TResult? Function( CopperEvent_CallState value)?  callState,TResult? Function( CopperEvent_Video value)?  video,TResult? Function( CopperEvent_VideoStopped value)?  videoStopped,}){
final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged() when accountsChanged != null:
return accountsChanged(_that);case CopperEvent_Joining() when joining != null:
return joining(_that);case CopperEvent_DeviceAdded() when deviceAdded != null:
return deviceAdded(_that);case CopperEvent_Registration() when registration != null:
return registration(_that);case CopperEvent_ConversationReady() when conversationReady != null:
return conversationReady(_that);case CopperEvent_ConversationRequest() when conversationRequest != null:
return conversationRequest(_that);case CopperEvent_ConversationRemoved() when conversationRemoved != null:
return conversationRemoved(_that);case CopperEvent_Loaded() when loaded != null:
return loaded(_that);case CopperEvent_Message() when message != null:
return message(_that);case CopperEvent_Updated() when updated != null:
return updated(_that);case CopperEvent_Composing() when composing != null:
return composing(_that);case CopperEvent_Reacted() when reacted != null:
return reacted(_that);case CopperEvent_Unreacted() when unreacted != null:
return unreacted(_that);case CopperEvent_Status() when status != null:
return status(_that);case CopperEvent_Transfer() when transfer != null:
return transfer(_that);case CopperEvent_NameFound() when nameFound != null:
return nameFound(_that);case CopperEvent_Profile() when profile != null:
return profile(_that);case CopperEvent_AccountMessage() when accountMessage != null:
return accountMessage(_that);case CopperEvent_IncomingCall() when incomingCall != null:
return incomingCall(_that);case CopperEvent_CallState() when callState != null:
return callState(_that);case CopperEvent_Video() when video != null:
return video(_that);case CopperEvent_VideoStopped() when videoStopped != null:
return videoStopped(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  accountsChanged,TResult Function( JoinStep step,  String detail)?  joining,TResult Function( String account,  bool done,  String error)?  deviceAdded,TResult Function( String account,  String state)?  registration,TResult Function( String account,  String conversation)?  conversationReady,TResult Function( String account,  String conversation,  String from)?  conversationRequest,TResult Function( String account,  String conversation)?  conversationRemoved,TResult Function( String account,  String conversation,  List<Message> messages)?  loaded,TResult Function( String account,  String conversation,  Message message)?  message,TResult Function( String account,  String conversation,  Message message)?  updated,TResult Function( String account,  String conversation,  String from,  bool composing)?  composing,TResult Function( String account,  String conversation,  String message,  Reaction reaction)?  reacted,TResult Function( String account,  String conversation,  String message,  String reaction)?  unreacted,TResult Function( String account,  String conversation,  String peer,  String message,  int state)?  status,TResult Function( String account,  String conversation,  String interaction,  String file,  TransferState state,  String path)?  transfer,TResult Function( String account,  String query,  int state,  String address,  String name)?  nameFound,TResult Function( String account,  String uri,  String name,  String photo)?  profile,TResult Function( String account,  String from,  Map<String, String> payloads)?  accountMessage,TResult Function( String account,  String call,  String from,  bool video)?  incomingCall,TResult Function( String account,  String call,  String state)?  callState,TResult Function( String id,  PlatformInt64 width,  PlatformInt64 height)?  video,TResult Function( String id)?  videoStopped,required TResult orElse(),}) {final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged() when accountsChanged != null:
return accountsChanged();case CopperEvent_Joining() when joining != null:
return joining(_that.step,_that.detail);case CopperEvent_DeviceAdded() when deviceAdded != null:
return deviceAdded(_that.account,_that.done,_that.error);case CopperEvent_Registration() when registration != null:
return registration(_that.account,_that.state);case CopperEvent_ConversationReady() when conversationReady != null:
return conversationReady(_that.account,_that.conversation);case CopperEvent_ConversationRequest() when conversationRequest != null:
return conversationRequest(_that.account,_that.conversation,_that.from);case CopperEvent_ConversationRemoved() when conversationRemoved != null:
return conversationRemoved(_that.account,_that.conversation);case CopperEvent_Loaded() when loaded != null:
return loaded(_that.account,_that.conversation,_that.messages);case CopperEvent_Message() when message != null:
return message(_that.account,_that.conversation,_that.message);case CopperEvent_Updated() when updated != null:
return updated(_that.account,_that.conversation,_that.message);case CopperEvent_Composing() when composing != null:
return composing(_that.account,_that.conversation,_that.from,_that.composing);case CopperEvent_Reacted() when reacted != null:
return reacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Unreacted() when unreacted != null:
return unreacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Status() when status != null:
return status(_that.account,_that.conversation,_that.peer,_that.message,_that.state);case CopperEvent_Transfer() when transfer != null:
return transfer(_that.account,_that.conversation,_that.interaction,_that.file,_that.state,_that.path);case CopperEvent_NameFound() when nameFound != null:
return nameFound(_that.account,_that.query,_that.state,_that.address,_that.name);case CopperEvent_Profile() when profile != null:
return profile(_that.account,_that.uri,_that.name,_that.photo);case CopperEvent_AccountMessage() when accountMessage != null:
return accountMessage(_that.account,_that.from,_that.payloads);case CopperEvent_IncomingCall() when incomingCall != null:
return incomingCall(_that.account,_that.call,_that.from,_that.video);case CopperEvent_CallState() when callState != null:
return callState(_that.account,_that.call,_that.state);case CopperEvent_Video() when video != null:
return video(_that.id,_that.width,_that.height);case CopperEvent_VideoStopped() when videoStopped != null:
return videoStopped(_that.id);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  accountsChanged,required TResult Function( JoinStep step,  String detail)  joining,required TResult Function( String account,  bool done,  String error)  deviceAdded,required TResult Function( String account,  String state)  registration,required TResult Function( String account,  String conversation)  conversationReady,required TResult Function( String account,  String conversation,  String from)  conversationRequest,required TResult Function( String account,  String conversation)  conversationRemoved,required TResult Function( String account,  String conversation,  List<Message> messages)  loaded,required TResult Function( String account,  String conversation,  Message message)  message,required TResult Function( String account,  String conversation,  Message message)  updated,required TResult Function( String account,  String conversation,  String from,  bool composing)  composing,required TResult Function( String account,  String conversation,  String message,  Reaction reaction)  reacted,required TResult Function( String account,  String conversation,  String message,  String reaction)  unreacted,required TResult Function( String account,  String conversation,  String peer,  String message,  int state)  status,required TResult Function( String account,  String conversation,  String interaction,  String file,  TransferState state,  String path)  transfer,required TResult Function( String account,  String query,  int state,  String address,  String name)  nameFound,required TResult Function( String account,  String uri,  String name,  String photo)  profile,required TResult Function( String account,  String from,  Map<String, String> payloads)  accountMessage,required TResult Function( String account,  String call,  String from,  bool video)  incomingCall,required TResult Function( String account,  String call,  String state)  callState,required TResult Function( String id,  PlatformInt64 width,  PlatformInt64 height)  video,required TResult Function( String id)  videoStopped,}) {final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged():
return accountsChanged();case CopperEvent_Joining():
return joining(_that.step,_that.detail);case CopperEvent_DeviceAdded():
return deviceAdded(_that.account,_that.done,_that.error);case CopperEvent_Registration():
return registration(_that.account,_that.state);case CopperEvent_ConversationReady():
return conversationReady(_that.account,_that.conversation);case CopperEvent_ConversationRequest():
return conversationRequest(_that.account,_that.conversation,_that.from);case CopperEvent_ConversationRemoved():
return conversationRemoved(_that.account,_that.conversation);case CopperEvent_Loaded():
return loaded(_that.account,_that.conversation,_that.messages);case CopperEvent_Message():
return message(_that.account,_that.conversation,_that.message);case CopperEvent_Updated():
return updated(_that.account,_that.conversation,_that.message);case CopperEvent_Composing():
return composing(_that.account,_that.conversation,_that.from,_that.composing);case CopperEvent_Reacted():
return reacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Unreacted():
return unreacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Status():
return status(_that.account,_that.conversation,_that.peer,_that.message,_that.state);case CopperEvent_Transfer():
return transfer(_that.account,_that.conversation,_that.interaction,_that.file,_that.state,_that.path);case CopperEvent_NameFound():
return nameFound(_that.account,_that.query,_that.state,_that.address,_that.name);case CopperEvent_Profile():
return profile(_that.account,_that.uri,_that.name,_that.photo);case CopperEvent_AccountMessage():
return accountMessage(_that.account,_that.from,_that.payloads);case CopperEvent_IncomingCall():
return incomingCall(_that.account,_that.call,_that.from,_that.video);case CopperEvent_CallState():
return callState(_that.account,_that.call,_that.state);case CopperEvent_Video():
return video(_that.id,_that.width,_that.height);case CopperEvent_VideoStopped():
return videoStopped(_that.id);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  accountsChanged,TResult? Function( JoinStep step,  String detail)?  joining,TResult? Function( String account,  bool done,  String error)?  deviceAdded,TResult? Function( String account,  String state)?  registration,TResult? Function( String account,  String conversation)?  conversationReady,TResult? Function( String account,  String conversation,  String from)?  conversationRequest,TResult? Function( String account,  String conversation)?  conversationRemoved,TResult? Function( String account,  String conversation,  List<Message> messages)?  loaded,TResult? Function( String account,  String conversation,  Message message)?  message,TResult? Function( String account,  String conversation,  Message message)?  updated,TResult? Function( String account,  String conversation,  String from,  bool composing)?  composing,TResult? Function( String account,  String conversation,  String message,  Reaction reaction)?  reacted,TResult? Function( String account,  String conversation,  String message,  String reaction)?  unreacted,TResult? Function( String account,  String conversation,  String peer,  String message,  int state)?  status,TResult? Function( String account,  String conversation,  String interaction,  String file,  TransferState state,  String path)?  transfer,TResult? Function( String account,  String query,  int state,  String address,  String name)?  nameFound,TResult? Function( String account,  String uri,  String name,  String photo)?  profile,TResult? Function( String account,  String from,  Map<String, String> payloads)?  accountMessage,TResult? Function( String account,  String call,  String from,  bool video)?  incomingCall,TResult? Function( String account,  String call,  String state)?  callState,TResult? Function( String id,  PlatformInt64 width,  PlatformInt64 height)?  video,TResult? Function( String id)?  videoStopped,}) {final _that = this;
switch (_that) {
case CopperEvent_AccountsChanged() when accountsChanged != null:
return accountsChanged();case CopperEvent_Joining() when joining != null:
return joining(_that.step,_that.detail);case CopperEvent_DeviceAdded() when deviceAdded != null:
return deviceAdded(_that.account,_that.done,_that.error);case CopperEvent_Registration() when registration != null:
return registration(_that.account,_that.state);case CopperEvent_ConversationReady() when conversationReady != null:
return conversationReady(_that.account,_that.conversation);case CopperEvent_ConversationRequest() when conversationRequest != null:
return conversationRequest(_that.account,_that.conversation,_that.from);case CopperEvent_ConversationRemoved() when conversationRemoved != null:
return conversationRemoved(_that.account,_that.conversation);case CopperEvent_Loaded() when loaded != null:
return loaded(_that.account,_that.conversation,_that.messages);case CopperEvent_Message() when message != null:
return message(_that.account,_that.conversation,_that.message);case CopperEvent_Updated() when updated != null:
return updated(_that.account,_that.conversation,_that.message);case CopperEvent_Composing() when composing != null:
return composing(_that.account,_that.conversation,_that.from,_that.composing);case CopperEvent_Reacted() when reacted != null:
return reacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Unreacted() when unreacted != null:
return unreacted(_that.account,_that.conversation,_that.message,_that.reaction);case CopperEvent_Status() when status != null:
return status(_that.account,_that.conversation,_that.peer,_that.message,_that.state);case CopperEvent_Transfer() when transfer != null:
return transfer(_that.account,_that.conversation,_that.interaction,_that.file,_that.state,_that.path);case CopperEvent_NameFound() when nameFound != null:
return nameFound(_that.account,_that.query,_that.state,_that.address,_that.name);case CopperEvent_Profile() when profile != null:
return profile(_that.account,_that.uri,_that.name,_that.photo);case CopperEvent_AccountMessage() when accountMessage != null:
return accountMessage(_that.account,_that.from,_that.payloads);case CopperEvent_IncomingCall() when incomingCall != null:
return incomingCall(_that.account,_that.call,_that.from,_that.video);case CopperEvent_CallState() when callState != null:
return callState(_that.account,_that.call,_that.state);case CopperEvent_Video() when video != null:
return video(_that.id,_that.width,_that.height);case CopperEvent_VideoStopped() when videoStopped != null:
return videoStopped(_that.id);case _:
  return null;

}
}

}

/// @nodoc


class CopperEvent_AccountsChanged extends CopperEvent {
  const CopperEvent_AccountsChanged(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_AccountsChanged);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'CopperEvent.accountsChanged()';
}


}




/// @nodoc


class CopperEvent_Joining extends CopperEvent {
  const CopperEvent_Joining({required this.step, required this.detail}): super._();
  

 final  JoinStep step;
 final  String detail;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_JoiningCopyWith<CopperEvent_Joining> get copyWith => _$CopperEvent_JoiningCopyWithImpl<CopperEvent_Joining>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Joining&&(identical(other.step, step) || other.step == step)&&(identical(other.detail, detail) || other.detail == detail));
}


@override
int get hashCode => Object.hash(runtimeType,step,detail);

@override
String toString() {
  return 'CopperEvent.joining(step: $step, detail: $detail)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_JoiningCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_JoiningCopyWith(CopperEvent_Joining value, $Res Function(CopperEvent_Joining) _then) = _$CopperEvent_JoiningCopyWithImpl;
@useResult
$Res call({
 JoinStep step, String detail
});




}
/// @nodoc
class _$CopperEvent_JoiningCopyWithImpl<$Res>
    implements $CopperEvent_JoiningCopyWith<$Res> {
  _$CopperEvent_JoiningCopyWithImpl(this._self, this._then);

  final CopperEvent_Joining _self;
  final $Res Function(CopperEvent_Joining) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? step = null,Object? detail = null,}) {
  return _then(CopperEvent_Joining(
step: null == step ? _self.step : step // ignore: cast_nullable_to_non_nullable
as JoinStep,detail: null == detail ? _self.detail : detail // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_DeviceAdded extends CopperEvent {
  const CopperEvent_DeviceAdded({required this.account, required this.done, required this.error}): super._();
  

 final  String account;
 final  bool done;
 final  String error;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_DeviceAddedCopyWith<CopperEvent_DeviceAdded> get copyWith => _$CopperEvent_DeviceAddedCopyWithImpl<CopperEvent_DeviceAdded>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_DeviceAdded&&(identical(other.account, account) || other.account == account)&&(identical(other.done, done) || other.done == done)&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,account,done,error);

@override
String toString() {
  return 'CopperEvent.deviceAdded(account: $account, done: $done, error: $error)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_DeviceAddedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_DeviceAddedCopyWith(CopperEvent_DeviceAdded value, $Res Function(CopperEvent_DeviceAdded) _then) = _$CopperEvent_DeviceAddedCopyWithImpl;
@useResult
$Res call({
 String account, bool done, String error
});




}
/// @nodoc
class _$CopperEvent_DeviceAddedCopyWithImpl<$Res>
    implements $CopperEvent_DeviceAddedCopyWith<$Res> {
  _$CopperEvent_DeviceAddedCopyWithImpl(this._self, this._then);

  final CopperEvent_DeviceAdded _self;
  final $Res Function(CopperEvent_DeviceAdded) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? done = null,Object? error = null,}) {
  return _then(CopperEvent_DeviceAdded(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,done: null == done ? _self.done : done // ignore: cast_nullable_to_non_nullable
as bool,error: null == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_Registration extends CopperEvent {
  const CopperEvent_Registration({required this.account, required this.state}): super._();
  

 final  String account;
 final  String state;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_RegistrationCopyWith<CopperEvent_Registration> get copyWith => _$CopperEvent_RegistrationCopyWithImpl<CopperEvent_Registration>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Registration&&(identical(other.account, account) || other.account == account)&&(identical(other.state, state) || other.state == state));
}


@override
int get hashCode => Object.hash(runtimeType,account,state);

@override
String toString() {
  return 'CopperEvent.registration(account: $account, state: $state)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_RegistrationCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_RegistrationCopyWith(CopperEvent_Registration value, $Res Function(CopperEvent_Registration) _then) = _$CopperEvent_RegistrationCopyWithImpl;
@useResult
$Res call({
 String account, String state
});




}
/// @nodoc
class _$CopperEvent_RegistrationCopyWithImpl<$Res>
    implements $CopperEvent_RegistrationCopyWith<$Res> {
  _$CopperEvent_RegistrationCopyWithImpl(this._self, this._then);

  final CopperEvent_Registration _self;
  final $Res Function(CopperEvent_Registration) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? state = null,}) {
  return _then(CopperEvent_Registration(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_ConversationReady extends CopperEvent {
  const CopperEvent_ConversationReady({required this.account, required this.conversation}): super._();
  

 final  String account;
 final  String conversation;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ConversationReadyCopyWith<CopperEvent_ConversationReady> get copyWith => _$CopperEvent_ConversationReadyCopyWithImpl<CopperEvent_ConversationReady>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_ConversationReady&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation);

@override
String toString() {
  return 'CopperEvent.conversationReady(account: $account, conversation: $conversation)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ConversationReadyCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ConversationReadyCopyWith(CopperEvent_ConversationReady value, $Res Function(CopperEvent_ConversationReady) _then) = _$CopperEvent_ConversationReadyCopyWithImpl;
@useResult
$Res call({
 String account, String conversation
});




}
/// @nodoc
class _$CopperEvent_ConversationReadyCopyWithImpl<$Res>
    implements $CopperEvent_ConversationReadyCopyWith<$Res> {
  _$CopperEvent_ConversationReadyCopyWithImpl(this._self, this._then);

  final CopperEvent_ConversationReady _self;
  final $Res Function(CopperEvent_ConversationReady) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,}) {
  return _then(CopperEvent_ConversationReady(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_ConversationRequest extends CopperEvent {
  const CopperEvent_ConversationRequest({required this.account, required this.conversation, required this.from}): super._();
  

 final  String account;
 final  String conversation;
 final  String from;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ConversationRequestCopyWith<CopperEvent_ConversationRequest> get copyWith => _$CopperEvent_ConversationRequestCopyWithImpl<CopperEvent_ConversationRequest>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_ConversationRequest&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.from, from) || other.from == from));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,from);

@override
String toString() {
  return 'CopperEvent.conversationRequest(account: $account, conversation: $conversation, from: $from)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ConversationRequestCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ConversationRequestCopyWith(CopperEvent_ConversationRequest value, $Res Function(CopperEvent_ConversationRequest) _then) = _$CopperEvent_ConversationRequestCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String from
});




}
/// @nodoc
class _$CopperEvent_ConversationRequestCopyWithImpl<$Res>
    implements $CopperEvent_ConversationRequestCopyWith<$Res> {
  _$CopperEvent_ConversationRequestCopyWithImpl(this._self, this._then);

  final CopperEvent_ConversationRequest _self;
  final $Res Function(CopperEvent_ConversationRequest) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? from = null,}) {
  return _then(CopperEvent_ConversationRequest(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_ConversationRemoved extends CopperEvent {
  const CopperEvent_ConversationRemoved({required this.account, required this.conversation}): super._();
  

 final  String account;
 final  String conversation;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ConversationRemovedCopyWith<CopperEvent_ConversationRemoved> get copyWith => _$CopperEvent_ConversationRemovedCopyWithImpl<CopperEvent_ConversationRemoved>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_ConversationRemoved&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation);

@override
String toString() {
  return 'CopperEvent.conversationRemoved(account: $account, conversation: $conversation)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ConversationRemovedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ConversationRemovedCopyWith(CopperEvent_ConversationRemoved value, $Res Function(CopperEvent_ConversationRemoved) _then) = _$CopperEvent_ConversationRemovedCopyWithImpl;
@useResult
$Res call({
 String account, String conversation
});




}
/// @nodoc
class _$CopperEvent_ConversationRemovedCopyWithImpl<$Res>
    implements $CopperEvent_ConversationRemovedCopyWith<$Res> {
  _$CopperEvent_ConversationRemovedCopyWithImpl(this._self, this._then);

  final CopperEvent_ConversationRemoved _self;
  final $Res Function(CopperEvent_ConversationRemoved) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,}) {
  return _then(CopperEvent_ConversationRemoved(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_Loaded extends CopperEvent {
  const CopperEvent_Loaded({required this.account, required this.conversation, required  List<Message> messages}): _messages = messages,super._();
  

 final  String account;
 final  String conversation;
 final  List<Message> _messages;
 List<Message> get messages {
  if (_messages is EqualUnmodifiableListView) return _messages;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_messages);
}


/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_LoadedCopyWith<CopperEvent_Loaded> get copyWith => _$CopperEvent_LoadedCopyWithImpl<CopperEvent_Loaded>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Loaded&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&const DeepCollectionEquality().equals(other._messages, _messages));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,const DeepCollectionEquality().hash(_messages));

@override
String toString() {
  return 'CopperEvent.loaded(account: $account, conversation: $conversation, messages: $messages)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_LoadedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_LoadedCopyWith(CopperEvent_Loaded value, $Res Function(CopperEvent_Loaded) _then) = _$CopperEvent_LoadedCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, List<Message> messages
});




}
/// @nodoc
class _$CopperEvent_LoadedCopyWithImpl<$Res>
    implements $CopperEvent_LoadedCopyWith<$Res> {
  _$CopperEvent_LoadedCopyWithImpl(this._self, this._then);

  final CopperEvent_Loaded _self;
  final $Res Function(CopperEvent_Loaded) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? messages = null,}) {
  return _then(CopperEvent_Loaded(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,messages: null == messages ? _self._messages : messages // ignore: cast_nullable_to_non_nullable
as List<Message>,
  ));
}


}

/// @nodoc


class CopperEvent_Message extends CopperEvent {
  const CopperEvent_Message({required this.account, required this.conversation, required this.message}): super._();
  

 final  String account;
 final  String conversation;
 final  Message message;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_MessageCopyWith<CopperEvent_Message> get copyWith => _$CopperEvent_MessageCopyWithImpl<CopperEvent_Message>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Message&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,message);

@override
String toString() {
  return 'CopperEvent.message(account: $account, conversation: $conversation, message: $message)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_MessageCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_MessageCopyWith(CopperEvent_Message value, $Res Function(CopperEvent_Message) _then) = _$CopperEvent_MessageCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, Message message
});




}
/// @nodoc
class _$CopperEvent_MessageCopyWithImpl<$Res>
    implements $CopperEvent_MessageCopyWith<$Res> {
  _$CopperEvent_MessageCopyWithImpl(this._self, this._then);

  final CopperEvent_Message _self;
  final $Res Function(CopperEvent_Message) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? message = null,}) {
  return _then(CopperEvent_Message(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as Message,
  ));
}


}

/// @nodoc


class CopperEvent_Updated extends CopperEvent {
  const CopperEvent_Updated({required this.account, required this.conversation, required this.message}): super._();
  

 final  String account;
 final  String conversation;
 final  Message message;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_UpdatedCopyWith<CopperEvent_Updated> get copyWith => _$CopperEvent_UpdatedCopyWithImpl<CopperEvent_Updated>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Updated&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,message);

@override
String toString() {
  return 'CopperEvent.updated(account: $account, conversation: $conversation, message: $message)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_UpdatedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_UpdatedCopyWith(CopperEvent_Updated value, $Res Function(CopperEvent_Updated) _then) = _$CopperEvent_UpdatedCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, Message message
});




}
/// @nodoc
class _$CopperEvent_UpdatedCopyWithImpl<$Res>
    implements $CopperEvent_UpdatedCopyWith<$Res> {
  _$CopperEvent_UpdatedCopyWithImpl(this._self, this._then);

  final CopperEvent_Updated _self;
  final $Res Function(CopperEvent_Updated) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? message = null,}) {
  return _then(CopperEvent_Updated(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as Message,
  ));
}


}

/// @nodoc


class CopperEvent_Composing extends CopperEvent {
  const CopperEvent_Composing({required this.account, required this.conversation, required this.from, required this.composing}): super._();
  

 final  String account;
 final  String conversation;
 final  String from;
 final  bool composing;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ComposingCopyWith<CopperEvent_Composing> get copyWith => _$CopperEvent_ComposingCopyWithImpl<CopperEvent_Composing>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Composing&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.from, from) || other.from == from)&&(identical(other.composing, composing) || other.composing == composing));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,from,composing);

@override
String toString() {
  return 'CopperEvent.composing(account: $account, conversation: $conversation, from: $from, composing: $composing)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ComposingCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ComposingCopyWith(CopperEvent_Composing value, $Res Function(CopperEvent_Composing) _then) = _$CopperEvent_ComposingCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String from, bool composing
});




}
/// @nodoc
class _$CopperEvent_ComposingCopyWithImpl<$Res>
    implements $CopperEvent_ComposingCopyWith<$Res> {
  _$CopperEvent_ComposingCopyWithImpl(this._self, this._then);

  final CopperEvent_Composing _self;
  final $Res Function(CopperEvent_Composing) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? from = null,Object? composing = null,}) {
  return _then(CopperEvent_Composing(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as String,composing: null == composing ? _self.composing : composing // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class CopperEvent_Reacted extends CopperEvent {
  const CopperEvent_Reacted({required this.account, required this.conversation, required this.message, required this.reaction}): super._();
  

 final  String account;
 final  String conversation;
 final  String message;
 final  Reaction reaction;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ReactedCopyWith<CopperEvent_Reacted> get copyWith => _$CopperEvent_ReactedCopyWithImpl<CopperEvent_Reacted>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Reacted&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.message, message) || other.message == message)&&(identical(other.reaction, reaction) || other.reaction == reaction));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,message,reaction);

@override
String toString() {
  return 'CopperEvent.reacted(account: $account, conversation: $conversation, message: $message, reaction: $reaction)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ReactedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ReactedCopyWith(CopperEvent_Reacted value, $Res Function(CopperEvent_Reacted) _then) = _$CopperEvent_ReactedCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String message, Reaction reaction
});




}
/// @nodoc
class _$CopperEvent_ReactedCopyWithImpl<$Res>
    implements $CopperEvent_ReactedCopyWith<$Res> {
  _$CopperEvent_ReactedCopyWithImpl(this._self, this._then);

  final CopperEvent_Reacted _self;
  final $Res Function(CopperEvent_Reacted) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? message = null,Object? reaction = null,}) {
  return _then(CopperEvent_Reacted(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,reaction: null == reaction ? _self.reaction : reaction // ignore: cast_nullable_to_non_nullable
as Reaction,
  ));
}


}

/// @nodoc


class CopperEvent_Unreacted extends CopperEvent {
  const CopperEvent_Unreacted({required this.account, required this.conversation, required this.message, required this.reaction}): super._();
  

 final  String account;
 final  String conversation;
 final  String message;
 final  String reaction;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_UnreactedCopyWith<CopperEvent_Unreacted> get copyWith => _$CopperEvent_UnreactedCopyWithImpl<CopperEvent_Unreacted>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Unreacted&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.message, message) || other.message == message)&&(identical(other.reaction, reaction) || other.reaction == reaction));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,message,reaction);

@override
String toString() {
  return 'CopperEvent.unreacted(account: $account, conversation: $conversation, message: $message, reaction: $reaction)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_UnreactedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_UnreactedCopyWith(CopperEvent_Unreacted value, $Res Function(CopperEvent_Unreacted) _then) = _$CopperEvent_UnreactedCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String message, String reaction
});




}
/// @nodoc
class _$CopperEvent_UnreactedCopyWithImpl<$Res>
    implements $CopperEvent_UnreactedCopyWith<$Res> {
  _$CopperEvent_UnreactedCopyWithImpl(this._self, this._then);

  final CopperEvent_Unreacted _self;
  final $Res Function(CopperEvent_Unreacted) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? message = null,Object? reaction = null,}) {
  return _then(CopperEvent_Unreacted(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,reaction: null == reaction ? _self.reaction : reaction // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_Status extends CopperEvent {
  const CopperEvent_Status({required this.account, required this.conversation, required this.peer, required this.message, required this.state}): super._();
  

 final  String account;
 final  String conversation;
 final  String peer;
 final  String message;
 final  int state;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_StatusCopyWith<CopperEvent_Status> get copyWith => _$CopperEvent_StatusCopyWithImpl<CopperEvent_Status>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Status&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.peer, peer) || other.peer == peer)&&(identical(other.message, message) || other.message == message)&&(identical(other.state, state) || other.state == state));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,peer,message,state);

@override
String toString() {
  return 'CopperEvent.status(account: $account, conversation: $conversation, peer: $peer, message: $message, state: $state)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_StatusCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_StatusCopyWith(CopperEvent_Status value, $Res Function(CopperEvent_Status) _then) = _$CopperEvent_StatusCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String peer, String message, int state
});




}
/// @nodoc
class _$CopperEvent_StatusCopyWithImpl<$Res>
    implements $CopperEvent_StatusCopyWith<$Res> {
  _$CopperEvent_StatusCopyWithImpl(this._self, this._then);

  final CopperEvent_Status _self;
  final $Res Function(CopperEvent_Status) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? peer = null,Object? message = null,Object? state = null,}) {
  return _then(CopperEvent_Status(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,peer: null == peer ? _self.peer : peer // ignore: cast_nullable_to_non_nullable
as String,message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class CopperEvent_Transfer extends CopperEvent {
  const CopperEvent_Transfer({required this.account, required this.conversation, required this.interaction, required this.file, required this.state, required this.path}): super._();
  

 final  String account;
 final  String conversation;
 final  String interaction;
 final  String file;
 final  TransferState state;
 final  String path;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_TransferCopyWith<CopperEvent_Transfer> get copyWith => _$CopperEvent_TransferCopyWithImpl<CopperEvent_Transfer>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Transfer&&(identical(other.account, account) || other.account == account)&&(identical(other.conversation, conversation) || other.conversation == conversation)&&(identical(other.interaction, interaction) || other.interaction == interaction)&&(identical(other.file, file) || other.file == file)&&(identical(other.state, state) || other.state == state)&&(identical(other.path, path) || other.path == path));
}


@override
int get hashCode => Object.hash(runtimeType,account,conversation,interaction,file,state,path);

@override
String toString() {
  return 'CopperEvent.transfer(account: $account, conversation: $conversation, interaction: $interaction, file: $file, state: $state, path: $path)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_TransferCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_TransferCopyWith(CopperEvent_Transfer value, $Res Function(CopperEvent_Transfer) _then) = _$CopperEvent_TransferCopyWithImpl;
@useResult
$Res call({
 String account, String conversation, String interaction, String file, TransferState state, String path
});




}
/// @nodoc
class _$CopperEvent_TransferCopyWithImpl<$Res>
    implements $CopperEvent_TransferCopyWith<$Res> {
  _$CopperEvent_TransferCopyWithImpl(this._self, this._then);

  final CopperEvent_Transfer _self;
  final $Res Function(CopperEvent_Transfer) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? conversation = null,Object? interaction = null,Object? file = null,Object? state = null,Object? path = null,}) {
  return _then(CopperEvent_Transfer(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,conversation: null == conversation ? _self.conversation : conversation // ignore: cast_nullable_to_non_nullable
as String,interaction: null == interaction ? _self.interaction : interaction // ignore: cast_nullable_to_non_nullable
as String,file: null == file ? _self.file : file // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as TransferState,path: null == path ? _self.path : path // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_NameFound extends CopperEvent {
  const CopperEvent_NameFound({required this.account, required this.query, required this.state, required this.address, required this.name}): super._();
  

 final  String account;
 final  String query;
 final  int state;
 final  String address;
 final  String name;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_NameFoundCopyWith<CopperEvent_NameFound> get copyWith => _$CopperEvent_NameFoundCopyWithImpl<CopperEvent_NameFound>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_NameFound&&(identical(other.account, account) || other.account == account)&&(identical(other.query, query) || other.query == query)&&(identical(other.state, state) || other.state == state)&&(identical(other.address, address) || other.address == address)&&(identical(other.name, name) || other.name == name));
}


@override
int get hashCode => Object.hash(runtimeType,account,query,state,address,name);

@override
String toString() {
  return 'CopperEvent.nameFound(account: $account, query: $query, state: $state, address: $address, name: $name)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_NameFoundCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_NameFoundCopyWith(CopperEvent_NameFound value, $Res Function(CopperEvent_NameFound) _then) = _$CopperEvent_NameFoundCopyWithImpl;
@useResult
$Res call({
 String account, String query, int state, String address, String name
});




}
/// @nodoc
class _$CopperEvent_NameFoundCopyWithImpl<$Res>
    implements $CopperEvent_NameFoundCopyWith<$Res> {
  _$CopperEvent_NameFoundCopyWithImpl(this._self, this._then);

  final CopperEvent_NameFound _self;
  final $Res Function(CopperEvent_NameFound) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? query = null,Object? state = null,Object? address = null,Object? name = null,}) {
  return _then(CopperEvent_NameFound(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,query: null == query ? _self.query : query // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as int,address: null == address ? _self.address : address // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_Profile extends CopperEvent {
  const CopperEvent_Profile({required this.account, required this.uri, required this.name, required this.photo}): super._();
  

 final  String account;
 final  String uri;
 final  String name;
 final  String photo;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_ProfileCopyWith<CopperEvent_Profile> get copyWith => _$CopperEvent_ProfileCopyWithImpl<CopperEvent_Profile>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Profile&&(identical(other.account, account) || other.account == account)&&(identical(other.uri, uri) || other.uri == uri)&&(identical(other.name, name) || other.name == name)&&(identical(other.photo, photo) || other.photo == photo));
}


@override
int get hashCode => Object.hash(runtimeType,account,uri,name,photo);

@override
String toString() {
  return 'CopperEvent.profile(account: $account, uri: $uri, name: $name, photo: $photo)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_ProfileCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_ProfileCopyWith(CopperEvent_Profile value, $Res Function(CopperEvent_Profile) _then) = _$CopperEvent_ProfileCopyWithImpl;
@useResult
$Res call({
 String account, String uri, String name, String photo
});




}
/// @nodoc
class _$CopperEvent_ProfileCopyWithImpl<$Res>
    implements $CopperEvent_ProfileCopyWith<$Res> {
  _$CopperEvent_ProfileCopyWithImpl(this._self, this._then);

  final CopperEvent_Profile _self;
  final $Res Function(CopperEvent_Profile) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? uri = null,Object? name = null,Object? photo = null,}) {
  return _then(CopperEvent_Profile(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,uri: null == uri ? _self.uri : uri // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,photo: null == photo ? _self.photo : photo // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_AccountMessage extends CopperEvent {
  const CopperEvent_AccountMessage({required this.account, required this.from, required  Map<String, String> payloads}): _payloads = payloads,super._();
  

 final  String account;
 final  String from;
 final  Map<String, String> _payloads;
 Map<String, String> get payloads {
  if (_payloads is EqualUnmodifiableMapView) return _payloads;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableMapView(_payloads);
}


/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_AccountMessageCopyWith<CopperEvent_AccountMessage> get copyWith => _$CopperEvent_AccountMessageCopyWithImpl<CopperEvent_AccountMessage>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_AccountMessage&&(identical(other.account, account) || other.account == account)&&(identical(other.from, from) || other.from == from)&&const DeepCollectionEquality().equals(other._payloads, _payloads));
}


@override
int get hashCode => Object.hash(runtimeType,account,from,const DeepCollectionEquality().hash(_payloads));

@override
String toString() {
  return 'CopperEvent.accountMessage(account: $account, from: $from, payloads: $payloads)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_AccountMessageCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_AccountMessageCopyWith(CopperEvent_AccountMessage value, $Res Function(CopperEvent_AccountMessage) _then) = _$CopperEvent_AccountMessageCopyWithImpl;
@useResult
$Res call({
 String account, String from, Map<String, String> payloads
});




}
/// @nodoc
class _$CopperEvent_AccountMessageCopyWithImpl<$Res>
    implements $CopperEvent_AccountMessageCopyWith<$Res> {
  _$CopperEvent_AccountMessageCopyWithImpl(this._self, this._then);

  final CopperEvent_AccountMessage _self;
  final $Res Function(CopperEvent_AccountMessage) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? from = null,Object? payloads = null,}) {
  return _then(CopperEvent_AccountMessage(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as String,payloads: null == payloads ? _self._payloads : payloads // ignore: cast_nullable_to_non_nullable
as Map<String, String>,
  ));
}


}

/// @nodoc


class CopperEvent_IncomingCall extends CopperEvent {
  const CopperEvent_IncomingCall({required this.account, required this.call, required this.from, required this.video}): super._();
  

 final  String account;
 final  String call;
 final  String from;
 final  bool video;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_IncomingCallCopyWith<CopperEvent_IncomingCall> get copyWith => _$CopperEvent_IncomingCallCopyWithImpl<CopperEvent_IncomingCall>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_IncomingCall&&(identical(other.account, account) || other.account == account)&&(identical(other.call, call) || other.call == call)&&(identical(other.from, from) || other.from == from)&&(identical(other.video, video) || other.video == video));
}


@override
int get hashCode => Object.hash(runtimeType,account,call,from,video);

@override
String toString() {
  return 'CopperEvent.incomingCall(account: $account, call: $call, from: $from, video: $video)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_IncomingCallCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_IncomingCallCopyWith(CopperEvent_IncomingCall value, $Res Function(CopperEvent_IncomingCall) _then) = _$CopperEvent_IncomingCallCopyWithImpl;
@useResult
$Res call({
 String account, String call, String from, bool video
});




}
/// @nodoc
class _$CopperEvent_IncomingCallCopyWithImpl<$Res>
    implements $CopperEvent_IncomingCallCopyWith<$Res> {
  _$CopperEvent_IncomingCallCopyWithImpl(this._self, this._then);

  final CopperEvent_IncomingCall _self;
  final $Res Function(CopperEvent_IncomingCall) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? call = null,Object? from = null,Object? video = null,}) {
  return _then(CopperEvent_IncomingCall(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,call: null == call ? _self.call : call // ignore: cast_nullable_to_non_nullable
as String,from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as String,video: null == video ? _self.video : video // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class CopperEvent_CallState extends CopperEvent {
  const CopperEvent_CallState({required this.account, required this.call, required this.state}): super._();
  

 final  String account;
 final  String call;
 final  String state;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_CallStateCopyWith<CopperEvent_CallState> get copyWith => _$CopperEvent_CallStateCopyWithImpl<CopperEvent_CallState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_CallState&&(identical(other.account, account) || other.account == account)&&(identical(other.call, call) || other.call == call)&&(identical(other.state, state) || other.state == state));
}


@override
int get hashCode => Object.hash(runtimeType,account,call,state);

@override
String toString() {
  return 'CopperEvent.callState(account: $account, call: $call, state: $state)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_CallStateCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_CallStateCopyWith(CopperEvent_CallState value, $Res Function(CopperEvent_CallState) _then) = _$CopperEvent_CallStateCopyWithImpl;
@useResult
$Res call({
 String account, String call, String state
});




}
/// @nodoc
class _$CopperEvent_CallStateCopyWithImpl<$Res>
    implements $CopperEvent_CallStateCopyWith<$Res> {
  _$CopperEvent_CallStateCopyWithImpl(this._self, this._then);

  final CopperEvent_CallState _self;
  final $Res Function(CopperEvent_CallState) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? account = null,Object? call = null,Object? state = null,}) {
  return _then(CopperEvent_CallState(
account: null == account ? _self.account : account // ignore: cast_nullable_to_non_nullable
as String,call: null == call ? _self.call : call // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CopperEvent_Video extends CopperEvent {
  const CopperEvent_Video({required this.id, required this.width, required this.height}): super._();
  

 final  String id;
 final  PlatformInt64 width;
 final  PlatformInt64 height;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_VideoCopyWith<CopperEvent_Video> get copyWith => _$CopperEvent_VideoCopyWithImpl<CopperEvent_Video>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_Video&&(identical(other.id, id) || other.id == id)&&(identical(other.width, width) || other.width == width)&&(identical(other.height, height) || other.height == height));
}


@override
int get hashCode => Object.hash(runtimeType,id,width,height);

@override
String toString() {
  return 'CopperEvent.video(id: $id, width: $width, height: $height)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_VideoCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_VideoCopyWith(CopperEvent_Video value, $Res Function(CopperEvent_Video) _then) = _$CopperEvent_VideoCopyWithImpl;
@useResult
$Res call({
 String id, PlatformInt64 width, PlatformInt64 height
});




}
/// @nodoc
class _$CopperEvent_VideoCopyWithImpl<$Res>
    implements $CopperEvent_VideoCopyWith<$Res> {
  _$CopperEvent_VideoCopyWithImpl(this._self, this._then);

  final CopperEvent_Video _self;
  final $Res Function(CopperEvent_Video) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? id = null,Object? width = null,Object? height = null,}) {
  return _then(CopperEvent_Video(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,width: null == width ? _self.width : width // ignore: cast_nullable_to_non_nullable
as PlatformInt64,height: null == height ? _self.height : height // ignore: cast_nullable_to_non_nullable
as PlatformInt64,
  ));
}


}

/// @nodoc


class CopperEvent_VideoStopped extends CopperEvent {
  const CopperEvent_VideoStopped({required this.id}): super._();
  

 final  String id;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CopperEvent_VideoStoppedCopyWith<CopperEvent_VideoStopped> get copyWith => _$CopperEvent_VideoStoppedCopyWithImpl<CopperEvent_VideoStopped>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CopperEvent_VideoStopped&&(identical(other.id, id) || other.id == id));
}


@override
int get hashCode => Object.hash(runtimeType,id);

@override
String toString() {
  return 'CopperEvent.videoStopped(id: $id)';
}


}

/// @nodoc
abstract mixin class $CopperEvent_VideoStoppedCopyWith<$Res> implements $CopperEventCopyWith<$Res> {
  factory $CopperEvent_VideoStoppedCopyWith(CopperEvent_VideoStopped value, $Res Function(CopperEvent_VideoStopped) _then) = _$CopperEvent_VideoStoppedCopyWithImpl;
@useResult
$Res call({
 String id
});




}
/// @nodoc
class _$CopperEvent_VideoStoppedCopyWithImpl<$Res>
    implements $CopperEvent_VideoStoppedCopyWith<$Res> {
  _$CopperEvent_VideoStoppedCopyWithImpl(this._self, this._then);

  final CopperEvent_VideoStopped _self;
  final $Res Function(CopperEvent_VideoStopped) _then;

/// Create a copy of CopperEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? id = null,}) {
  return _then(CopperEvent_VideoStopped(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
