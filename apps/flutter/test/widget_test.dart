import 'package:flutter_test/flutter_test.dart';

import 'package:agentodo_flutter/main.dart';

void main() {
  testWidgets('renders shell title', (WidgetTester tester) async {
    await tester.pumpWidget(const AgentodoApp());
    await tester.pump();

    expect(find.text('Agent To Do'), findsWidgets);
    expect(find.text('Create To Do'), findsOneWidget);
  });
}
